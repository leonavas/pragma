use crate::Finding;
use oxc_ast::AstKind;
use oxc_ast::ast::Program;
use oxc_semantic::SemanticBuilder;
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
    "Audio", "BroadcastChannel", "CSS", "ClipboardItem", "DOMParser", "DocumentFragment", "Element", "EventSource", "Image",
    "IntersectionObserver", "MutationObserver", "Node", "NodeFilter", "Notification", "Option", "PerformanceObserver", "Range",
    "ResizeObserver", "Selection", "ShadowRoot", "Worker", "XMLHttpRequest", "alert", "cancelAnimationFrame", "cancelIdleCallback",
    "confirm", "customElements", "devicePixelRatio", "document", "getComputedStyle", "getSelection", "history", "indexedDB", "innerHeight",
    "innerWidth", "isSecureContext", "localStorage", "location", "matchMedia", "open", "origin", "print", "prompt",
    "removeEventListener", "requestAnimationFrame", "requestIdleCallback", "screen", "scroll", "scrollBy", "scrollTo", "scrollX", "scrollY", "sessionStorage",
    "visualViewport", "window",
];

fn known(name: &str, server: bool) -> bool {
    LANGUAGE.contains(&name)
        || SERVER.contains(&name)
        || (!server && (BROWSER.contains(&name) || name.ends_with("Event") || name.ends_with("Element") || name.starts_with("HTML") || name.starts_with("SVG")))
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
        if known(name, server) {
            continue;
        }
        for &id in references {
            let node = scoping.get_reference(id).node_id();
            if let AstKind::UnaryExpression(unary) = nodes.parent_kind(node)
                && unary.operator.is_typeof()
            {
                continue;
            }
            let start = nodes.kind(node).span().start;
            found.push((start, RULE_UNDEFINED, format!("`{name}` is not defined: import it, declare it or pass it as a parameter{}", hint(name))));
        }
    }
}
