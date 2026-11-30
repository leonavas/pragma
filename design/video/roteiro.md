# Roteiro: vídeo explicativo do pragma

Duração alvo: 3:00 a 3:30. Tom: direto, técnico, confiante.
Números marcados com `[medir]` precisam de medição real antes da gravação.

Mensagem central: **o pragma faz a IA entregar um site bom e rápido, sempre.**
Três pilares para vender:
1. Performance de HTML puro, com componentes e reatividade.
2. Um binário em Rust: compilador, linter, servidor e bundler. Sem Vite, sem config.
3. Feito para agentes: instruções claras e um linter que não deixa o agente errar.

---

## 1. Gancho (0:00–0:15)

**Narração**
> Peça para uma IA criar um site. Ela vai te devolver uma de duas coisas: um app React, ou um
> arquivo de HTML, CSS e JavaScript puro. Uma é lenta. A outra não escala.
> E se a IA pudesse entregar o melhor dos dois, sempre?

**Visual**
- Prompt sendo digitado num agente: "crie uma landing page com um formulário".
- Tela divide em dois resultados: `App.jsx` + `node_modules` de um lado, `index.html` do outro.

---

## 2. O problema: frameworks pesados (0:15–0:40)

**Narração**
> A web moderna se acostumou a mandar um framework inteiro para o navegador antes de mostrar
> qualquer coisa. Runtime, virtual DOM, hidratação. Para uma página com um botão e um formulário,
> o usuário baixa, interpreta e executa dezenas de kilobytes de JavaScript.
> Isso custa tempo de carregamento, bateria e conversão, principalmente no celular.

**Visual**
- Barra de tamanho de JS por página: "hello world" em React/Next `[medir]` kB gzip.
- Timeline do DevTools: download → parse → execute → hydrate, com a página "morta" até o fim.
- Celular médio carregando devagar (throttling 4G).

---

## 3. Os melhores frameworks melhoram, mas não resolvem (0:40–1:05)

**Narração**
> Os frameworks topo de linha sabem disso. O Astro manda zero JavaScript por padrão, mas quando
> você precisa de reatividade, volta a carregar uma ilha com React, Vue ou Svelte, e o runtime
> vem junto. O SvelteKit compila e entrega bem menos, mas ainda manda runtime, router e
> hidratação em toda página.
> É sempre uma troca: ou página leve sem reatividade, ou reatividade com bundle maior.

**Visual**
- Três colunas lado a lado, mesma página com um contador:
  - Astro estático: 0 kB, contador não funciona.
  - Astro + ilha React: `[medir]` kB.
  - SvelteKit: `[medir]` kB.
- Balança oscilando entre "leve" e "reativo".

---

## 4. O que as LLMs fazem (1:05–1:25)

**Narração**
> Hoje, boa parte do código web é escrita por agentes. Sem instrução específica, eles fazem
> React, porque é o que mais aparece no treino. Ou fazem HTML, CSS e JavaScript puros.
> E o HTML puro é o mais rápido: nada de runtime, nada de hidratação, o navegador faz o que já
> sabe fazer.

**Visual**
- Lighthouse do arquivo HTML puro: 100.
- Lighthouse do app React gerado: nota menor `[medir]`.

---

## 5. Por que HTML puro não escala (1:25–1:45)

**Narração**
> Mas HTML puro não escala. Não tem componente, então o mesmo header é copiado em dez páginas.
> Não tem estado reativo, então cada interação vira `querySelector` e `addEventListener` à mão.
> Não tem build: todo o CSS e todo o JS vão para todas as páginas. E sem regra, cada arquivo que
> o agente escreve sai de um jeito diferente.

**Visual**
- Mesmo bloco de header duplicado em vários arquivos, um deles com uma diferença sutil (bug).
- `app.js` crescendo com handlers soltos.
- `styles.css` de 3000 linhas carregado numa página que usa 40.

---

## 6. pragma: a web nativa que escala (1:45–2:10)

**Narração**
> Esse é o pragma. Um componente é um arquivo `.html`, com markup, `<script>` e `<style>`.
> Sem JSX, sem virtual DOM. Um `let` é estado, uma função é uma ação, e a tela atualiza sozinha.
> No build, cada página recebe só o JavaScript e o CSS que usa. Uma página com contador carrega
> 5 kB de JavaScript; uma página que só mostra conteúdo, estática ou SSR, carrega zero. E chega pronta: o primeiro paint já é o estado
> final, sem esperar hidratação.
> A performance do HTML puro, com componentes e reatividade. Sem troca.

**Visual**
- Código do componente contador (README) aparecendo linha a linha, com destaque em
  `let count`, `@click` e `{$count}`.
- Saída do `pragma build` com o tamanho de JS por página.
- Balança da cena 3 para: "leve" e "reativo" no mesmo lado.

---

## 7. Um binário em Rust (2:10–2:35)

**Narração**
> E tudo isso é um único binário, escrito em Rust. Ele compila, checa, serve e empacota os
> pacotes npm. Sem Vite, sem esbuild, sem arquivo de config, sem `node_modules` de ferramenta.
> Instalou, funciona.
> Dentro dele tem um linter em Rust que checa JavaScript, HTML, CSS, acessibilidade e as
> ferramentas para agentes, em milissegundos `[medir]`. Classe CSS que não existe, tag sem
> fechar, botão sem label: o build não passa.

**Visual**
- Lista de ferramentas de um projeto comum (vite, esbuild, eslint, prettier, postcss, tailwind,
  config files) sendo riscadas e substituídas por um ícone: `pragma`.
- Terminal: `pragma new` → `pragma dev` → `pragma check` → `pragma build`, cada um instantâneo.
- `pragma check` com tempo de execução na tela.

---

## 8. Feito para agentes (2:35–3:10)

**Narração**
> E o pragma foi feito para ser escrito por IA. Todo app já nasce com um `AGENTS.md` e a
> documentação completa dentro do projeto: instruções claras, um jeito de fazer cada coisa.
> O agente não precisa adivinhar padrão, nem escolher entre dez bibliotecas.
> Quando ele erra, o linter responde com arquivo, linha, coluna, a regra e a correção. O agente
> lê, corrige e segue, até zero erros. A regra não está num prompt que o agente pode esquecer:
> está no binário, e ele não consegue quebrar.
> No fim, qualquer agente entrega o mesmo resultado: um site rápido, acessível e bem
> estruturado. E cada formulário ainda vira uma ferramenta que outros agentes podem chamar.

**Visual**
- `AGENTS.md` e `.pragma/docs/` abertos no editor, rolando.
- Loop do agente: escreve código fora da regra → `pragma check` mostra
  `arquivo:linha:coluna regra → fix` → agente corrige → `0 errors, 0 warnings`.
- Mesmo prompt em agentes diferentes (Claude, Codex, Cursor) → mesma estrutura de projeto.
- Comparativo final, mesma página: React/Next, Astro + ilha, SvelteKit, pragma (JS e Lighthouse).

---

## 9. Fechamento (3:10–3:30)

**Narração**
> pragma. A performance do HTML puro, com componentes, reatividade e regras que um agente não
> consegue quebrar. Um binário, zero config.
> Instale com uma linha, ou entregue o prompt para o seu agente.

**Visual**
- `curl -fsSL .../install.sh | sh` → `pragma new my-app` → `pragma dev`.
- O prompt do README na tela ("Read https://pragma.leonavas.com/llms-full.txt and create...").
- Logo + pragma.leonavas.com.

---

## Pendências antes de gravar

- Medir os números `[medir]` com a mesma página (contador + formulário) em cada framework, e o
  tempo do `pragma check` num app real.
- Decidir: narração em PT ou EN, e se vai ter legenda na outra língua.
- Decidir formato: tela gravada + motion, ou vídeo gerado (fframes).
