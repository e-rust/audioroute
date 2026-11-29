<img src="assets/images/icon.png" width="96" alt="">

# audioroute

Roteador de áudio para Windows com **latência de estúdio**. Ligue qualquer entrada (microfone, o som
que toca numa saída) a qualquer saída (fone, caixa de som) desenhando cabos num canvas, inclusive
entre computadores da mesma rede.

![O canvas do audioroute: microfones e saídas ligados por cabos, um computador da rede e o painel do cabo selecionado](docs/tela.png)

- **Cabos virtuais** com ganho, mudo e mixagem: vários microfones numa saída, um microfone em
  várias saídas.
- **WASAPI direto**: modo compartilhado de baixa latência ou **exclusivo** (5 ms por padrão), por
  dispositivo.
- **Compensação de drift**: cada cabo acompanha a diferença de relógio entre os dois dispositivos e
  reamostra, sem estalos nem atraso crescente.
- **Atraso por dispositivo** para alinhar caixas em lugares diferentes, à mão ou pelo
  **sincronismo automático**: cada saída toca um som curto de teste, um microfone escuta, e os atrasos
  são acertados para todas tocarem juntas (a rede até um participante entra na medida).
- **Som do Windows**: um cabo fixo leva o som de todos os programas à saída que você escolher (troca
  a saída padrão do sistema).
- **Rede local**: o computador "participante" é encontrado sozinho, e os dispositivos dele aparecem
  no canvas do "controlador principal".
- **Um arquivo só**: `audioroute.exe`, sem instalador. Fechar a janela deixa o app na bandeja,
  com o áudio rodando.
- **Interface nativa** feita com o Aylis (Direct2D), sem navegador embutido.

## Requisitos

- Windows 10 ou 11 (64 bits)

## Uso

1. Baixe o `audioroute.exe` em [**Releases**](https://github.com/e-rust/audioroute/releases/latest) e abra.
2. Escolha **Controlador principal**.
3. Arraste do conector à direita de uma entrada 🎤 até o conector à esquerda de uma saída 🔊.
4. Clique num cabo para ajustar o volume, ou num dispositivo para escolher modo, período e atraso.
5. Para alinhar várias caixas, ligue os cabos, clique em **Sincronizar**, escolha o microfone (no
   lugar de onde você ouve) e as saídas, e clique em **Medir**. Confira e clique em **Aplicar atrasos**.

### Em rede

1. Em outro computador da mesma rede, abra o `audioroute.exe` e escolha **Participante**.
2. Ele conecta sozinho ao controlador; os dispositivos dele aparecem no canvas com o nome do
   computador. Se a rede bloquear a busca automática, digite no participante o endereço que o
   controlador mostra no topo da tela (ex.: `192.168.0.10`).
3. Na primeira vez, o Firewall do Windows pergunta se o app pode usar a rede: permita em **redes
   privadas** nos dois computadores.

Portas usadas: UDP 47800 (descoberta), TCP 47801 (controle) e UDP dinâmica (áudio).

> Ainda não há senha: qualquer audioroute da mesma rede local pode entrar como participante.

## Compilar

O audioroute é um projeto do Aylis (`audioroute.aylisproj`):
a tela fica em `forms/` (desenhada na IDE do Aylis), as imagens em `assets/` e o código do app em
`rust/`. Precisa do [Rust](https://rustup.rs) (alvo MSVC) e do Aylis nesta máquina.

- Na IDE do Aylis: abra o `audioroute.aylisproj` e use **Compilar** ou **Executar**.
- Pela linha de comando:

  ```bat
  aylis-tool build audioroute.aylisproj --release
  ```

Gera `release\audioroute.exe`, com os forms e as imagens embutidos. A IDE mantém a junção
`.aylis\sdk` até o Aylis desta máquina (fora do git) e o código gerado dos forms em
`rust\generated\` (não edite: o seu código fica em `rust\src\`).

Testes do motor: `cargo test --workspace` na raiz.

## Estrutura

```
audioroute.aylisproj  o projeto do Aylis (forms, tema, ícone, publicação)
forms/main.json       a tela: escolha do papel, canvas do controlador, painéis, participante
assets/images         o ícone do app (PNG e o SVG de origem)
rust/src              o app: handlers do form, controlador, participante, monitor e backend
rust/generated        o que a IDE gera a partir dos forms (acesso tipado e registro)
crates/core           tipos, identidade, config e motor (rotas, mix, drift, reamostrador)
crates/wasapi         backend Windows (WASAPI)
crates/control        fachada usada pela interface
crates/net            rede: descoberta, controle por TCP, áudio por UDP
crates/virtual        alto-falante e microfone virtuais no canvas (fala com o driver)
crates/cli            audioroute-cli: --list, --probe, --measure, rodar um config.json
driver/               alto-falante e microfone virtuais (driver de kernel, em desenvolvimento)
```

O [PLANO.md](PLANO.md) tem as decisões do projeto e as próximas etapas.

## Licença

[MIT](LICENSE)
