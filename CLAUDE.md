# audioroute: guia para agentes

O app é um projeto do Aylis (`audioroute.aylisproj`): a tela em `forms\main.json`, o ícone em
`assets\images`, o código do app em `rust\` (workspace próprio) e o motor de áudio em `crates\`
(workspace da raiz). Texto em português do Brasil; nomes de código em inglês.

- **A tela é desenhada no form**, não criada em execução: painéis, diálogos (`MessageDialog`),
  bandeja (`TrayIcon`) e as linhas da lista do participante (modelos do `VirtualList`) estão no
  JSON. Os nós e cabos do canvas são dados do `NodeGraph`, não componentes.
- `rust\generated\` é refeito pela IDE ("Gerar código" ou `aylis-tool generate
  audioroute.aylisproj`): não edite. Handlers em `rust\src\forms\main.rs`; o que cada tela faz em
  `controller.rs` e `participant.rs`; o estado e as operações do motor em `backend.rs`; a thread
  de níveis e estatísticas em `monitor.rs`.
- Compilar: pela IDE do Aylis ou `aylis-tool build audioroute.aylisproj --release`
  (→ `release\audioroute.exe`). Com o projeto aberto na IDE, mude forms e código por ela (MCP
  `aylis`), não por fora.
- Testes do motor: `cargo test --workspace` na raiz.
- O driver de kernel (`driver\`) só é testado na VM Hyper-V (`driver\vm`).
