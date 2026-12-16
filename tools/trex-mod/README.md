# FerrugemCraft / Horizon — T-Rex (projeto-fonte)

Alvo: Minecraft Rust Horizon 26.3, SDK `28dd8299b5bfb6fee5340fd33fc538d38bca3919` conforme `tools/rustcraft/README.md` do fork. Não é mod Java, Forge, Fabric ou Bedrock.

**Status: fonte não compilada. Não é um HMOD instalável.** O ambiente de geração não possui Rust, SDK nem acesso de rede no terminal. O código usa a documentação do fork, mas o compilador deve validar os nomes de hooks, métodos, formatos de registro, draw atlas e ABI. O APK e PC precisam da mesma versão do mod e de uma implementação WASM compatível.

## Build
Instalar Rust e a ferramenta `cargo-horizon-mod` da mesma revisão do SDK. Se a revisão não estiver publicada no repositório upstream, usar o fork correspondente.

```powershell
cargo install --locked --git https://github.com/michaelwork123job-collab/horizon --rev 28dd8299b5bfb6fee5340fd33fc538d38bca3919 cargo-horizon-mod
cargo horizon-mod build --wasm
cargo horizon-mod check target/horizon-mod/trex.hmod
```

O próprio SDK grava `[wasm]`, sha512, toolchain e `mod.wasm`. Não criar manualmente uma entrada WASM ou renomear este zip para `.hmod`. Se o SDK não estiver acessível, obter o SDK exato do motor em uso. A versão do launcher não precisa ser recompilada para carregar um HMOD WASM válido, desde que o motor ofereça os hooks requeridos. 

## Testes de aceitação (a executar no jogo)
1. Criar mundo de teste (backup); instalar o mesmo HMOD em PC e Android; verificar registro e erros no log. Testar `/summon trex:tyrannosaurus`; conferir ovo de invocação e aba Dinossauros. Cópia de spawn egg com `entity_data` requer validação do comportamento no Horizon; caso o template não honre a identidade, implementar ItemPart no SDK.
2. Confirmar que o renderizador registrado mostra o rex e não o lobo utilizado exclusivamente como template de entidade. Verificar sprites e UVs; avaliar tempo de render (8.722 triângulos convertidos, quad por triângulo, pode ser elevado em WASM).
3. Testar spawn natural em planícies/florestas/savanas; confirmar categoria de spawn do template lobo, espaço livre, peso raro e densidade. Em mundo já gerado, usar chunks novos se necessário.
4. Montar degraus de um bloco, escadas, lajes, valas, desníveis de 1–3 blocos e corredor estreito: verificar navegação, salto, descida por gravidade, colisão, ausência de teleporte e rotas impossíveis. Hitbox única de 3,4 × 4,6, não multipart: cauda/focinho podem excedê-la. O motor deve controlar `NoAI` + `navigation_ticks`; caso a API exata não exponha isso, adaptar ao GoalSpec ou implementação nativa do motor (não simular teleporte).
5. Colocar vacas, ovelhas e porcos a 15 blocos; verificar seleção, fuga, perseguição, mordida em alcance com linha de visão, alimentação após morte confirmada, descanso e abandono de caminhos bloqueados. Testar briga territorial com dois rexes, recuo com vida baixa, e não atacar jogadores aleatoriamente. O mapa de metabolismo é em RAM e reinicia no unload; restrição territorial usa a memória de home da entidade, se o motor salvar o atributo.
6. Conferir áudio OGG, animações durante LAN, morte, entrada tardia e reconexão. Confirmar spawn egg, compatibilidade com outros mods, desempenho e ausência de colisões visuais. Não considerar concluído antes de testar todos os pontos.

## O que foi portado
- Geometria, textura JPEG original (convertida para PNG) e rig do HTML de entrada; versão reduzida para o renderer do Horizon, com resolução maior no focinho e pés. A geometria original está no GLB separado. Não há geração de imagem por IA.
- Oito sons convertidos da síntese JavaScript original para OGG Vorbis.
- Máquina de estados Rust: patrulha, farejo, caça, corrida, ataque com wind-up, alimentação, intimidação territorial, fuga, sono e recuperação; pathfinding do motor, gravidade e salto de recuperação. Rabada é uma pose disponível, sem lógica de dano territorial específica implementada.
- Renderer com 19 ossos, pesos reproduzidos, poses originais adaptadas, IK planar em locomoção, aterrissagem e eventos de estado sincronizados por payload de servidor. A geometria reduzida não é uma cópia exata da malha de 120 mil triângulos.
- Dados de spawn, texturas de item, sons e traduções. A simulação depende de hooks do SDK e ainda não foi integrada/testada dentro do jogo.

## Referências de API
No fork `michaelwork123job-collab/horizon`, ramo `rustcraft`:
- `docs/modding/src/reference/manifest.md`
- `docs/modding/src/how-to/content-mods.md`
- `docs/modding/src/how-to/client/entity-renderers.md`
- `docs/modding/src/how-to/client/networking.md`
- `docs/modding/src/how-to/world/spawning.md`
- `crates/horizon-mod-vocab/src/host/mobs.rs`, `entities.rs`, `draw.rs`


## Compilação no GitHub Actions
A branch `trex-hmod-build` contém o workflow independente `trex-hmod-build.yml`. Ele usa o checkout exato do motor, compila o WASM e valida `trex.hmod` antes de publicar o artefato de execução. Não altera o launcher nem a branch rustcraft.
