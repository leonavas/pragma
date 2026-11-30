pub const DIR: &str = "core";

pub const MARKERS: &[&str] = &["core/boot.js", "core/base.css"];

// frozen at 3904823, the last commit before `.pragma/`: upgrade removes only these
pub const FILES: &[&str] = &[
    "core/base.css",
    "core/boot.js",
    "core/directives.js",
    "core/docs/classes.md",
    "core/docs/cli.md",
    "core/docs/componentes.md",
    "core/docs/components.md",
    "core/docs/css.md",
    "core/docs/dados.md",
    "core/docs/data.md",
    "core/docs/diretivas.md",
    "core/docs/estado.md",
    "core/docs/estrutura.md",
    "core/docs/logs.md",
    "core/docs/overlays.md",
    "core/docs/packages.md",
    "core/docs/pacotes.md",
    "core/docs/performance.md",
    "core/docs/rotas.md",
    "core/docs/routes.md",
    "core/docs/sintaxe.md",
    "core/docs/state.md",
    "core/docs/structure.md",
    "core/docs/syntax.md",
    "core/docs/webmcp.md",
    "core/loader.js",
    "core/log.js",
    "core/overlay.js",
    "core/page.js",
    "core/props.js",
    "core/router.js",
    "core/server/handler.js",
    "core/server/log.js",
    "core/server/node.mjs",
    "core/server/platform.js",
    "core/server/render.js",
    "core/state.js",
    "core/theme.js",
];

pub const SERVER_DIR: [&str; 2] = ["core", "server"];

pub const IMPORT_PREFIX: &str = "/core/";

pub const STATE_MODULE: &str = "core/state.js";
