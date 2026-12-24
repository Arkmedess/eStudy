# Cópias de bibliotecas

## `iced_wgpu` 0.14.0

É o pacote publicado no crates.io, com uma correção.

- **O defeito:** em computadores sem Vulkan, o app desenha com OpenGL. Ali, cada desenho com bordas suavizadas apagava os cartões e botões já pintados.
- **A causa:** o recorte do último desenho continuava valendo quando o `wgpu` juntava as amostras da suavização. Fora do recorte sobrava a imagem de um desenho anterior.
- **A correção:** `reset_scissor`, em `src/triangle/msaa.rs`, chamada no fim de `render`, em `src/triangle.rs`.

O `wgpu` já corrigiu isso no próprio código, mas em uma versão mais nova que a usada pelo Iced 0.14. Ao subir o Iced, apague esta pasta e o `[patch.crates-io]` do `Cargo.toml` e rode `bash scripts/bench_and_validate.sh`: a validação completa compara OpenGL com Vulkan e reprova se o defeito voltar.
