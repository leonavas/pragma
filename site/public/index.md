# The web framework for agents, with rules they can't bend.

Agents: the full docs are one file at https://pragma.leonavas.com/llms-full.txt (index: https://pragma.leonavas.com/llms.txt). This page in HTML: https://pragma.leonavas.com/. For agents: https://pragma.leonavas.com/agents.md.

Fast as plain HTML, structured to scale. Paste this into your coding agent. It reads the docs, builds the app and checks every line.

```
Read https://pragma.leonavas.com/llms-full.txt and create a pragma app that [describe your app]. Install pragma if missing, or validate the version with pragma -V and .pragma/version and run pragma self-update and pragma upgrade if outdated. Follow the AGENTS.md that pragma new writes into the app, and finish with pragma check --strict at zero errors and zero warnings.
```

- [Install the CLI yourself](#install)
- [Read the guide](https://pragma.leonavas.com/guide)

## The speed of one HTML file, built to scale

No framework beats plain HTML, CSS and JS in one file. It just doesn't scale.

pragma gives that code a structure that grows: routes, components, stores, one way to do each thing. The build keeps the speed: prebuilt HTML, no virtual DOM, one JS chunk per route and only the CSS each page can match.

## Install

One Rust binary compiles, checks, serves and bundles npm packages: no Vite, no esbuild, no config. Node 22 or newer only runs your `.server.js` files.

Linux and macOS: run the one-line installer. Windows: download the binary from [GitHub Releases](https://github.com/leonavas/pragma/releases/latest).

```sh
curl -fsSL https://raw.githubusercontent.com/leonavas/pragma/main/install.sh | sh
pragma -V
```

From source (any platform with Cargo):

```sh
git clone https://github.com/leonavas/pragma
cd pragma
cargo install --path core/cli/crates/pragma-cli
```

Then `pragma new my-app`, `cd my-app` and `pragma dev`. [Start with the guide](https://pragma.leonavas.com/guide).

Update the CLI with `pragma self-update` (GitHub Releases). Update `.pragma/` (runtime, docs, `base.css`, `version`) inside an app with `pragma upgrade`.

```sh
pragma self-update
pragma upgrade
```

## This framework is for agents. If you're still reading this instead of asking your agent to try it, it's not for you yet. Come back in 6 months.

[Hand it to your agent](https://pragma.leonavas.com/agents.md)

## Nobody argues about frameworks anymore. The agent picks one.

Most people who build with an LLM don't know frontend. They ask for React or Angular because those are the names they know, and ship slow pages.

Some don't care and get plain HTML and JavaScript. Nothing beats it on speed. Nothing about it scales: it eats context, turns into a tangle, and the agent loses the thread.

Some know a bit more and pick SvelteKit, Astro or htmx. Good tools, made for people who read docs.

**pragma is made for the agent:**

- The minimum lint that stops the tangle: one way to do each thing, and every error names the rule and the fix.
- Components and reactivity on what the browser already has: ES modules, `<template>`, `<dialog>`, popover, view transitions.
- One Rust binary compiles, lints and validates. No Vite, no config.
- Plain JavaScript. Never TypeScript.
- WebMCP by default: every form is a tool an agent in the browser can call. A page with a .md next to it answers in markdown when an agent asks.

## One file: markup, script and style

A component is one .html file. A top-level `let` is state, a function is an action, and `{path}` puts a value in the text. Add a task: the action changes `tasks` and the runtime updates the list. No hooks, no virtual DOM. The form is also a WebMCP tool: an agent in the browser can call `add_task`.

This is the whole component, read from disk when the page renders: the source you see is the source that runs.

```html
<script>
  let draft = ''
  let tasks = [
    { id: 1, title: 'Feed the office cat' },
    { id: 2, title: 'Deploy on Friday' },
  ]

  function add(event) {
    const form = new FormData(event.target)
    const id = tasks.length + 1
    tasks.push({ id, title: form.get('title') })
    draft = ''
  }
</script>

<div class="grid w-full max-w-xs gap-3">
  <p class="font-mono text-xs uppercase tracking-wider text-muted">
    Mission checklist · {$tasks.length}
  </p>
  <ul class="grid gap-1.5">
    <for task in $tasks key=task.id>
      <li class="rounded-lg border border-line bg-surface px-3 py-2 text-sm">
        {task.title}
      </li>
    </for>
  </ul>
  <form class="flex gap-2" @submit="add"
    toolname="add_task"
    tooldescription="Add a task to the demo list">
    <input class="flex-1 rounded-lg border border-line bg-surface px-3 py-1.5 text-sm"
      name="title" required aria-label="New task"
      placeholder="Blame DNS…"
      toolparamdescription="Title of the task"
      :model="$draft">
    <button class="btn btn-primary">Add</button>
  </form>
</div>
```

- `add_task`: Add a task to the demo list
  - `title`: Title of the task

## Four constraints, enforced by the compiler

### Native

A page or a component is one .html file: the markup, its `<script>` and its `<style>`. Its data comes from the .server.js with the same name. No JSX, no virtual DOM, no framework between you and the platform.

```
routes/
  index.html
  shop/[id].html          markup, <script>, <style>
  shop/[id].server.js     load, server actions
  shop/_components/
    cart-button/cart-button.html
```

### Closed

Braces put a value in text, a colon binds an attribute, a dot a class, an at sign an event, a dollar sign names the script's state. Conditions and loops are tags. Anything outside that list is a build error, not a convention.

```html
<for task in $visible key=task.id>
  <li .done="task.done">
    <input type="checkbox" @change="toggle(task)">
    {task.title}
  </li>
</for>
```

### Small

The starter page loads 6.7 kB of JavaScript, gzip, router and runtime included. A page with no interaction loads none. Each page preloads only the modules it imports, and pragma build prints the JS size of each page.

```
$ pragma build
page      JS raw   JS gzip     JS br  CSS gzip
/        15.1 KB    6.7 KB    6.5 KB    4.1 KB
1 page(s)
```

### Agent-first

Every app ships with AGENTS.md and its docs. pragma check answers with file, line, column, rule and fix, so an agent corrects itself in one pass instead of guessing. Every form is a WebMCP tool, and a page can answer in markdown.

```
routes/index.html:8:4 error [html/unknown-name]
  $count is not declared in the script of routes/index.html:
  add `let count = …` (state), `export let count = …` (prop)
  or `function count() { … }`
+ let count = 0
no problems found
```

## Every feature, running on this page's runtime

Each example shows its real source files next to the live result. The code you read is the code that renders. [Browse all examples](https://pragma.leonavas.com/examples).

- [Syntax](https://pragma.leonavas.com/examples/syntax): {path}, bindings, events, blocks, motion
- [Components](https://pragma.leonavas.com/examples/components): one file, props, slots
- [State and actions](https://pragma.leonavas.com/examples/state): let, functions, derived values, mount, services
- [Stores](https://pragma.leonavas.com/examples/stores): shared and persisted state
- [Styling](https://pragma.leonavas.com/examples/styling): utilities, theme tokens, component CSS, dark mode
- [Layout](https://pragma.leonavas.com/examples/layout): flex, grid, responsive, sticky
- [Routing](https://pragma.leonavas.com/examples/routing): files as routes, params, layouts, query
- [Data and SSR](https://pragma.leonavas.com/examples/data): load, actions, redirects, endpoints, streams
- [Forms](https://pragma.leonavas.com/examples/forms): inputs, select, validation, submit
- [Overlays](https://pragma.leonavas.com/examples/overlays): modal, alert, dropdown, Back button
- [npm packages](https://pragma.leonavas.com/examples/packages): tree-shaken per package
- [Performance](https://pragma.leonavas.com/examples/performance): JS chunks, lazy-loaded code
- [Logs](https://pragma.leonavas.com/examples/logs): OpenTelemetry, client and server
- [SEO and head](https://pragma.leonavas.com/examples/seo): title, meta, Open Graph
- [WebMCP](https://pragma.leonavas.com/examples/webmcp): forms as tools for agents
