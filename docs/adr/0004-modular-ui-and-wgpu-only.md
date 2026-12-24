# ADR-0004: Modularização da UI por Módulos Donos, `Element::map`, `AppEffect` e Backend Único `wgpu`

* **Status:** aceito
* **Data:** 2026-12-17
* **Decisores:** Equipe eStudy
* **Estende:** [ADR-0001](./0001-rust-iced-wgpu.md)
* **Módulos Afetados:** `estudy-domain`, `estudy-ui-kit`, `estudy-ui`, `estudy-desktop`, `estudy-preview`

## 1. Contexto e Declaração do Problema
Com a evolução até a `v0.7.1`, a camada de interface acumulou acoplamento entre fatias e concentração excessiva em arquivos únicos (`app.rs` com mais de 3.200 linhas e `home/view.rs` com mais de 2.500 linhas). O shell e a Home acessam vetores crus de outras fatias (`projects`, `calendar`, `bookshelf`, `habits`, `second_brain`, `studies`), duplicam dados legados em `HomeDashboardData` e criam centenas de closures genéricas `<Message: Clone>` / `Arc<dyn Fn>`.

Ao mesmo tempo, `Cargo.toml` mantinha `"tiny-skia"` ativo em conjunto com `"iced/wgpu"` em `estudy-desktop`, compilando dois renderizadores simultaneamente, enquanto `estudy-preview` permanecia desconectado de `estudy-ui`.

## 2. Direcionadores de Decisão (Drivers)
* Destravar iteração rápida e segura na interface sem que mudanças em uma tela exijam editar arquivos gigantes ou outras fatias.
* Garantir fonte única de verdade por módulo: quem detém os dados expõe a API interna de leitura/resumo e os próprios previews.
* Usar exclusivamente renderização `wgpu` para maior fluidez visual e menor tempo de compilação.
* Manter teto de memória privada (`RssAnon <= 45 MiB`), zero `unsafe` e testes automatizados cobrindo estado e construção de `view()`.

## 3. Decisões Arquiteturais

### 3.1 Backend Único `wgpu` (Remoção de `tiny-skia`)
* `iced` no workspace passa a habilitar `"wgpu"` diretamente e remove `"tiny-skia"`, eliminando a dupla compilação `iced_tiny_skia` + `iced_wgpu` e as features `gpu`/`cpu` dos binários.
* Em ambientes sem GPU dedicada, a própria camada Vulkan/Mesa (`lavapipe`/`llvmpipe`) atende como fallback de driver sem duplicar renderizadores no código Rust.
* Sem Vulkan, o `wgpu` usa OpenGL. O `iced_wgpu` 0.14 precisa de uma correção para isso, guardada em [`third_party/`](../../third_party/README.md) até o Iced usar um `wgpu` mais novo.

### 3.2 Módulos Donos + API Interna (`pub(crate)`)
* Cada fatia em `crates/estudy-ui/src/features/<modulo>/` é a única dona do seu estado e coleções (`pub(crate)` para campos internos).
* Consultas transversais (badges de navegação na sidebar, entradas da paleta `Ctrl+K`, resumos e cartões da Home, popups rápidos e busca de capas) são expostas como métodos/DTOs de leitura pelo próprio módulo dono, evitando duplicação em `HomeDashboardData` ou loops manuais no shell.
* Utilitários visuais ou de formatação compartilhados entre múltiplas telas ficam em `crates/estudy-ui/src/shared/` ou `crates/estudy-ui-kit`, nunca importados de dentro de `features/projects/modals.rs`.

### 3.3 Idiomas Rust & Iced 0.14 (`Element::map`, `AppEffect`, `canvas::Cache`, `image::Handle`)
* **Composição MVU:** views internas retornam `Element<'_, ModuleMessage>` e os pais aplicam `.map(...)` na fronteira, eliminando assinaturas `<Message: Clone>` e alocações `Arc<dyn Fn>` por frame.
* **Efeitos explícitos:** `EstudyApp::update` passa a retornar efeitos declarativos (`Vec<AppEffect>`) em vez de `()` com flags de polling e persistência síncrona em cada `CursorMoved`.
* **Cache de desenho e imagens:** gráficos em `Canvas` (`NotesGraphProgram`, `FocusRingProgram`, `GardenBedProgram`) usam `canvas::Cache` persistente no estado e cálculo de layout cacheado fora de eventos de mouse; capas e miniaturas armazenam `image::Handle` pronto ao carregar bytes, nunca recriado dentro de `view()`.
* **Identificadores leves:** `EntityId` deriva `Copy` (espesso apenas 16 bytes como `Uuid`) para eliminar `.clone()` repetitivo nos estados.

### 3.4 Preview Real e Smoke Tests de `view()`
* `apps/estudy-preview` conecta-se a `estudy-ui` para renderizar telas e cartões reais com dados de exemplo, temas e viewports (`1360×840`, `950×960`).
* A suíte `crates/estudy-ui/tests/` exercita `app.view()` em todas as rotas, overlays e escalas de fonte (`FontScale`).

## 4. Consequências e Trade-offs
* **Impacto Positivo:** Compilação de backend único mais enxuta, fronteiras claras entre fatias, fim da duplicação entre Home e módulos donos, FPS estável no grafo de notas e iteração visual direta no `estudy-preview`.
* **Impacto Negativo / Débito Aceito:** Exige refatoração incremental em 5 etapas (fatiamento de `app.rs`, `home/view.rs` e adaptação dos testes legados de `HomeDashboardData`).
* **Critério de Verificação:** Toda etapa deve manter `cargo clippy --workspace --all-targets -- -D warnings` zerado, suíte completa passando e `RssAnon <= 45 MiB` em `scripts/bench_and_validate.sh`.
