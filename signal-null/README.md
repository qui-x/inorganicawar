# SIGNAL//NULL

Jogo de ação e exploração lateral desenvolvido em Rust e Macroquad, com prioridade para dispositivos Android em orientação horizontal.

## Idioma

O idioma oficial de toda a experiência jogável é **português brasileiro**. Nomes próprios e identificadores ficcionais permanecem como SIGNAL//NULL, PALIMPSESTO, NEXUS, ECHO e N-0. A terminologia científica deve respeitar o uso consagrado em português.

## Estrutura

- `src/engine`: ciclo de aplicação, estados, cenas e recursos.
- `src/gameplay`: personagem, habilidades, física, entidades e regras de jogo.
- `src/interface`: menus, HUD, controles e componentes visuais.
- `src/narrative`: diálogos, registros, eventos e progressão narrativa.
- `src/audio`: música, efeitos e gerenciamento de áudio.
- `src/platform`: integração e particularidades de cada plataforma.
- `docs/ARQUITETURA.md`: decisões e limites arquiteturais.
- `docs/PLANO_30_PARTES.md`: plano de produção e critérios de conclusão.

A estrutura modular é introduzida gradualmente. O protótipo jogável existente permanece preservado enquanto os sistemas são extraídos e integrados nas próximas partes.

## Protótipo atual

O protótipo inclui movimentação lateral, salto, fragmentos coletáveis, energia, cinco representações científicas, habilidades específicas iniciais, barreiras e controles por teclado/toque. Esses recursos ainda precisam de validação funcional e visual sistemática.

## Executar no computador

```sh
cd signal-null
cargo run
```

## Compilar para Android

A compilação automatizada usa GitHub Actions e `cargo-quad-apk`. O artefato APK só será considerado disponível quando a execução terminar com sucesso e o arquivo for publicado nos artefatos da execução. Compilação bem-sucedida não substitui testes em dispositivo Android físico.

## Diretrizes permanentes

1. Não alterar a branch principal durante o desenvolvimento desta versão.
2. Preservar mecânicas existentes ao reorganizar o código.
3. Manter separação entre lógica de jogo, interface, narrativa, áudio e plataforma.
4. Evitar dependências circulares entre módulos.
5. Centralizar textos visíveis ao jogador para facilitar revisão linguística.
6. Validar cada parte por compilação, integração e testes adequados.
