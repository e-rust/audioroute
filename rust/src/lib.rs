//! audioroute: o aplicativo. Criado pela IDE do Aylis (o código é seu; o que a IDE refaz fica
//! em `generated/`).
//!
//! Camadas:
//! 1. o motor (os crates de `../crates`): WASAPI, cabos, rede, dispositivos virtuais;
//! 2. [`backend`]: o estado do app (o papel, o serviço, a rede) e as operações, sem tela;
//! 3. [`monitor`]: a thread que leva níveis, estatísticas e mudanças para a tela;
//! 4. a tela: o form `frmMain` (`forms/main.json`), os handlers em `src/forms/main.rs` e o
//!    que cada tela faz em [`controller`], [`participant`] e [`sync`] (o sincronismo pelo
//!    microfone).

/// O que a IDE gera: as structs dos forms, o acesso tipado e o registro (e os arquivos
/// dos forms, em `src/forms/`).
#[rustfmt::skip]
#[path = "../generated/mod.rs"]
pub mod generated;

mod backend;
mod controller;
mod firewall;
mod monitor;
mod participant;
mod sync;

/// Cria o aplicativo: tema, idioma, assets e os forms marcados como "criar no início",
/// com os handlers de todos os forms registrados.
///
/// No desenvolvimento os arquivos vêm da pasta do projeto; no aplicativo publicado,
/// de dentro do executável.
pub fn app() -> Result<aylis::Application, aylis::Error> {
    let mut app = aylis::Application::bundled(aylis::include_project!())?;
    generated::register(&mut app.ui);
    Ok(app)
}
