# Arquitetura técnica — SIGNAL//NULL

**Versão:** 1.0  
**Estado:** fundação arquitetural aprovada para implementação incremental  
**Tecnologia-base:** Rust + Macroquad  
**Plataforma prioritária:** Android, orientação horizontal  
**Idioma do produto:** português brasileiro

## 1. Objetivos

A arquitetura deve permitir que o jogo cresça sem concentrar todas as responsabilidades em `main.rs`. Deve favorecer manutenção, testes, iteração rápida e preservação do protótipo existente.

Princípios:
- Uma responsabilidade principal por módulo.
- Dependências explícitas e preferencialmente unidirecionais.
- Regras de jogo independentes da apresentação sempre que possível.
- Interface como consumidora do estado do jogo, não como proprietária das regras.
- Recursos carregados e liberados de maneira previsível.
- Nenhuma alteração de plataforma deve exigir reescrever a lógica central.
- Textos apresentados ao jogador devem estar em português brasileiro.

## 2. Camadas e responsabilidades

### Motor (`engine`)
Coordena o ciclo da aplicação, estados globais, cenas, transições, relógio do jogo e carregamento de recursos. Não deve conter regras específicas de combate ou conteúdo de capítulos.

### Jogabilidade (`gameplay`)
Contém personagem, movimentação, colisões, habilidades, energia, entidades, obstáculos, inimigos, chefes, pontuação e regras de sobrevivência. Deve expor estado e operações que a interface possa apresentar sem duplicar regras.

### Interface (`interface`)
Contém menus, HUD, indicadores, diálogos visuais, componentes e mapeamento de controles. A interface envia intenções ao jogo; não altera diretamente dados internos de entidades.

### Narrativa (`narrative`)
Contém diálogos, registros ECHO, eventos, condições de desbloqueio, progressão dos capítulos e decisões narrativas. Não deve depender de detalhes gráficos.

### Áudio (`audio`)
Centraliza música, efeitos sonoros, volumes, canais e eventos de áudio. A jogabilidade e a narrativa solicitam eventos sonoros por uma interface definida, sem controlar diretamente os dispositivos de áudio.

### Plataforma (`platform`)
Isola diferenças de Android e desktop, ciclo de vida, orientação, áreas seguras, persistência e integração específica do sistema operacional.

## 3. Organização prevista

```text
signal-null/
├── Cargo.toml
├── quad-apk.toml
├── README.md
├── docs/
│   ├── ARQUITETURA.md
│   └── PLANO_30_PARTES.md
└── src/
    ├── main.rs
    ├── lib.rs
    ├── engine/
    ├── gameplay/
    ├── interface/
    ├── narrative/
    ├── audio/
    └── platform/
```

A estrutura interna será ampliada conforme cada sistema for implementado. Não serão criados arquivos vazios para funcionalidades ainda sem contrato definido.

## 4. Direção de dependências

Fluxo conceitual:

```text
Plataforma ──> Motor ──> Jogabilidade
                  ├────> Interface
                  ├────> Narrativa
                  └────> Áudio
```

Os módulos podem compartilhar tipos pequenos e estáveis, mas devem evitar dependência circular. A camada de interface não deve ser a fonte de verdade de energia, vida, pontuação ou estado de missão.

## 5. Ciclo principal

O ciclo de aplicação deverá evoluir para uma sequência clara:
1. Obter o tempo do quadro e eventos de entrada.
2. Atualizar o estado da aplicação e da cena.
3. Processar intenções do jogador.
4. Atualizar simulação e regras de jogabilidade.
5. Processar eventos narrativos e de áudio.
6. Preparar a apresentação.
7. Renderizar a cena e a interface.
8. Aguardar o próximo quadro.

A ordem exata será consolidada durante as partes de motor e controles.

## 6. Dados e persistência

O progresso deve ser separado das estruturas temporárias da sessão. Salvamentos precisam de versão de esquema para permitir evolução sem invalidar dados antigos. Configurações de usuário e progresso de campanha devem ser tratados separadamente.

## 7. Convenções de código

- Nomes de módulos, tipos e funções em português? **Não.** Identificadores internos seguem convenção Rust em inglês técnico simples ou termos de domínio consistentes; textos visíveis ao jogador são sempre em português brasileiro.
- Tipos e funções usam `PascalCase` e `snake_case`, respectivamente.
- Evitar abreviações sem significado claro.
- Constantes globais em `SCREAMING_SNAKE_CASE`.
- Comentários explicam decisões e invariantes, não repetem o código.
- Dependências novas exigem justificativa de necessidade e impacto no Android.

## 8. Compatibilidade e qualidade

Toda alteração deve preservar o protótipo funcional, compilar para desktop e manter o alvo Android. A validação de Android inclui compilação automatizada e, quando houver APK disponível, instalação e teste em dispositivo real.

## 9. Estado atual e limitações conhecidas

A implementação inicial ainda concentra a simulação em `src/main.rs`. A Parte 01 registra a arquitetura de destino e cria os pontos de entrada dos módulos. A extração efetiva da lógica será feita por etapas, com testes para evitar regressões.

A pipeline Android já alcança a etapa de compilação, mas a execução observada falhou porque `cargo-quad-apk` exige a variável `NDK_HOME`. A configuração será corrigida na fundação do projeto.
