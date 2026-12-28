use crate::Finding;
use oxc_ast::AstKind;
use oxc_ast::ast::Program;
use oxc_semantic::{NodeId, Semantic, SemanticBuilder};
use oxc_span::GetSpan;

pub const RULE_UNDEFINED: &str = "js/undefined-name";

const LANGUAGE: &[&str] = &[
    "AggregateError", "Array", "ArrayBuffer", "AsyncDisposableStack", "Atomics", "BigInt", "BigInt64Array", "BigUint64Array", "Boolean",
    "DataView", "Date", "DisposableStack", "Error", "EvalError", "FinalizationRegistry", "Float16Array", "Float32Array", "Float64Array",
    "Function", "Infinity", "Int16Array", "Int32Array", "Int8Array", "Intl", "Iterator", "JSON", "Map", "Math", "NaN", "Number", "Object",
    "Promise", "Proxy", "RangeError", "ReferenceError", "Reflect", "RegExp", "Set", "SharedArrayBuffer", "String", "SuppressedError",
    "Symbol", "SyntaxError", "Temporal", "TypeError", "URIError", "Uint16Array", "Uint32Array", "Uint8Array", "Uint8ClampedArray",
    "WeakMap", "WeakRef", "WeakSet", "WebAssembly", "arguments", "decodeURI", "decodeURIComponent", "encodeURI", "encodeURIComponent",
    "escape", "eval", "globalThis", "isFinite", "isNaN", "parseFloat", "parseInt", "undefined", "unescape",
];

const SERVER: &[&str] = &[
    "AbortController", "AbortSignal", "Blob", "ByteLengthQueuingStrategy", "Cache", "CacheStorage", "CloseEvent", "CompressionStream",
    "CountQueuingStrategy", "Crypto", "CryptoKey", "CustomEvent", "DOMException", "DecompressionStream", "Event", "EventTarget", "File",
    "FixedLengthStream", "FormData", "HTMLRewriter", "Headers", "IdentityTransformStream", "MessageChannel", "MessageEvent", "MessagePort",
    "Navigator", "Performance", "ReadableByteStreamController", "ReadableStream", "ReadableStreamBYOBReader", "ReadableStreamDefaultController",
    "ReadableStreamDefaultReader", "Request", "Response", "SubtleCrypto", "TextDecoder", "TextDecoderStream", "TextEncoder",
    "TextEncoderStream", "TransformStream", "TransformStreamDefaultController", "URL", "URLPattern", "URLSearchParams", "WebSocket",
    "WebSocketPair", "WritableStream", "WritableStreamDefaultController", "WritableStreamDefaultWriter", "addEventListener", "atob", "btoa",
    "caches", "clearInterval", "clearTimeout", "console", "crypto", "fetch", "navigator", "performance", "queueMicrotask", "reportError",
    "scheduler", "self", "setInterval", "setTimeout", "structuredClone",
];

const BROWSER: &[&str] = &[
    "alert", "cancelAnimationFrame", "cancelIdleCallback", "confirm", "cookieStore", "createImageBitmap", "crossOriginIsolated",
    "customElements", "devicePixelRatio", "document", "getComputedStyle", "getSelection", "history", "indexedDB", "innerHeight",
    "innerWidth", "isSecureContext", "launchQueue", "localStorage", "location", "matchMedia", "moveBy", "moveTo", "navigation", "open",
    "opener", "origin", "outerHeight", "outerWidth", "pageXOffset", "pageYOffset", "postMessage", "print", "prompt", "removeEventListener",
    "requestAnimationFrame", "requestIdleCallback", "resizeBy", "resizeTo", "screen", "screenLeft", "screenTop", "screenX", "screenY",
    "scroll", "scrollBy", "scrollTo", "scrollX", "scrollY", "sessionStorage", "showDirectoryPicker", "showOpenFilePicker",
    "showSaveFilePicker", "speechSynthesis", "trustedTypes", "visualViewport", "window",
];

const BROWSER_TYPES: &str = include_str!("browser_globals.txt");

const IN_PAGE: &[&str] = &["evaluate", "evaluateHandle", "evaluateOnNewDocument", "waitForFunction", "$eval", "$$eval"];

fn in_browser(name: &str) -> bool {
    BROWSER.contains(&name)
        || name.ends_with("Event")
        || name.ends_with("Element")
        || name.starts_with("HTML")
        || name.starts_with("SVG")
        || BROWSER_TYPES.lines().any(|line| line == name)
}

fn passed_to_page(semantic: &Semantic, node: NodeId) -> bool {
    matches!(semantic.nodes().parent_kind(node), AstKind::CallExpression(call)
        if call.callee.is_member_expression() && call.callee_name().is_some_and(|name| IN_PAGE.contains(&name)))
}

fn runs_in_page(semantic: &Semantic, node: NodeId) -> bool {
    let nodes = semantic.nodes();
    nodes.ancestor_ids(node).any(|id| {
        let name = match nodes.kind(id) {
            AstKind::Function(function) => function.id.as_ref(),
            AstKind::ArrowFunctionExpression(_) => None,
            _ => return false,
        };
        let name = name.or_else(|| match nodes.parent_kind(id) {
            AstKind::VariableDeclarator(declarator) => declarator.id.get_binding_identifier(),
            _ => None,
        });
        passed_to_page(semantic, id)
            || name.is_some_and(|name| semantic.symbol_references(name.symbol_id()).any(|reference| passed_to_page(semantic, reference.node_id())))
    })
}

fn hint(name: &str) -> &'static str {
    match name {
        "process" | "Buffer" | "require" | "module" | "exports" | "__dirname" | "__filename" | "global" | "setImmediate" => {
            " (a Node global; the server runs on Workers: read secrets and bindings from `env` in the server context, import node: modules explicitly)"
        }
        _ => "",
    }
}

pub fn check(program: &Program, server: bool, found: &mut Vec<Finding>) {
    let semantic = SemanticBuilder::new().with_build_nodes(true).build(program).semantic;
    let scoping = semantic.scoping();
    let nodes = semantic.nodes();
    for (name, references) in scoping.root_unresolved_references() {
        let name = name.as_str();
        let browser = in_browser(name);
        if LANGUAGE.contains(&name) || SERVER.contains(&name) || (browser && !server) {
            continue;
        }
        for &id in references {
            let node = scoping.get_reference(id).node_id();
            if let AstKind::UnaryExpression(unary) = nodes.parent_kind(node)
                && unary.operator.is_typeof()
            {
                continue;
            }
            if browser && runs_in_page(&semantic, node) {
                continue;
            }
            let start = nodes.kind(node).span().start;
            found.push((start, RULE_UNDEFINED, format!("`{name}` is not defined: import it, declare it or pass it as a parameter{}", hint(name))));
        }
    }
}
