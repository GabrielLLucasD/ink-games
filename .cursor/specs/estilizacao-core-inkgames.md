# Estilização centralizada do front InkGames

## Objetivo

Centralizar no core do app a estilização do front de todos os jogos, para que um módulo novo herde o visual padrão, com cabeçalho e home alinhados à identidade InkGames.

## Critérios de aceite

- A folha de estilo e o casco visual (cabeçalho, fundo, links, botões e cards da home) ficam no core do app (`party-app`); telas de jogo, inclusive Sócios de merda, usam esse visual padrão e não trazem folha própria de tema.
- Um módulo de jogo novo, ao ser registrado no app, herda o mesmo fundo, links, botões, cabeçalho e layout de card da home, sem precisar copiar CSS de outro jogo.
- O cabeçalho de todas as rotas do app mostra a logo do InkGames centralizada; a logo é o arquivo `inkgames_logo.png` copiado de `$HOME/Downloads/inkgames_logo.png` para os assets públicos do app.
- O fundo permanece escuro.
- Links usam azul claro `#7EB6FF`.
- Botões usam, por padrão, azul `#175daf`.
- Na home, o título é `Jogos` e o subtítulo é `Ink Jogos para animar os roles`.
- Cada jogo na home é um card com imagem pequena à esquerda, o nome do jogo e um subtítulo com a faixa de jogadores (mínimo–máximo).
- O card de Sócios de merda usa a imagem `sociosmerda_logo.png` copiada de `$HOME/Downloads/sociosmerda_logo.png` para os assets públicos do app.
- Testes unitários cobrem o comportamento desta tarefa.
- O build do projeto funciona e todos os testes passam sem erros.

## Fora do escopo

- Criar jogos novos, alterar regras, pontuação, lobby ou API.
- Redesign de tipografia, ícones extras ou tema claro.
- Painel admin visual.
- Commit ou push, salvo pedido explícito.

## Observações

- Origem das imagens, fora do repositório até a implementação: `$HOME/Downloads/inkgames_logo.png` (2048×2048 PNG) e `$HOME/Downloads/sociosmerda_logo.png` (2048×2048 PNG). Copiar para o projeto na implementação; não deixar o app depender de `~/Downloads`.
- O cabeçalho atual é o texto “InkGames”; passa a ser a logo, ainda com link para a home.
- A home atual usa o título “Jogos da festa” e o texto “Cada pessoa entra pelo celular. A TV abre a tela compartilhada.”; ambos saem desta tela.
- Hoje os botões são `#e85d4c` e os links `#ffb347`; passam às cores deste contrato.
- A faixa de jogadores no card continua vindo de `min_players` e `max_players` do jogo registrado.
