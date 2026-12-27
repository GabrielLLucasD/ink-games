# Melhorias de UI do módulo Sócios de merda

## Objetivo

Reorganizar e estilizar as telas do módulo Sócios de merda para o fluxo de entrar na sala, gerenciar o lobby, jogar os turnos e revelar o resultado da votação ficar claro no celular.

## Critérios de aceite

- A tela inicial do jogo (`/jogo/amigos-de-merda`) mostra primeiro a seção de entrar em uma sala (código + entrar).
- Abaixo dessa seção há um divider visual e, em seguida, a seção de criar sala.
- Essa tela inicial não exibe o texto de faixa de jogadores (`2 a 16 jogadores` ou equivalente).
- No lobby da sala, o host vê no topo uma seção própria de gerenciamento, separada do restante da página, com a configuração do número de rodadas (10 a 50) e o botão de iniciar partida.
- No lobby, o botão de encerrar partida não aparece; ele só surge depois que a partida foi iniciada.
- Abaixo do gerenciamento do host, cada jogador (incluindo o host) vê a mesma seção para informar o apelido.
- A lista de jogadores fica na última seção do lobby, em lista estilizada.
- Jogadores que não são host não veem a seção de gerenciamento.
- Depois que a partida começa, os botões de gerenciamento do host ficam numa seção pequena no fim da página e não se misturam com os botões de ação do jogo (votar, etc.).
- Durante os turnos, a tela do jogador usa animações simples de transição e o placar aparece em cards, com visual de jogo.
- Quando todos os jogadores da sala votarem, a interface mostra uma animação de loading por 2 segundos.
- Depois desses 2 segundos, aparecem os totais de votos e o nome do jogador mais votado em destaque (todos empatados em primeiro, se houver empate).
- A visão pública continua sem revelar quem votou em quem.
- Testes unitários cobrem o comportamento desta tarefa.
- O build do projeto funciona e todos os testes passam sem erros.

## Fora do escopo

- Alterar regras de pontuação, mínimo/máximo de jogadores, faixa de rodadas ou API de perguntas.
- Implementar Quiplash, Spyfall ou outro jogo.
- Redesign da homepage geral do InkGames além do que esta tarefa pede na landing do jogo.
- Commit ou push, salvo pedido explícito.

## Observações

- Trabalho na branch `modulo-amigos-de-merda`.
- O host configura rodadas, não quantidade de jogadores.
- A landing atual mostra criar sala acima de entrar e o texto `2 a 16 jogadores`; os dois pontos mudam neste contrato.
- No lobby atual, apelido, lista, rodadas e ações do host estão misturados; a ordem passa a ser: gerenciamento (só host) → apelido → lista de jogadores.
- Encerrar partida continua sendo ação do host depois do início; no lobby ela não deve aparecer.
- O loading de 2 segundos vale quando a votação fecha porque todos votaram. Encerrar votação pelo host sem todos terem votado permanece o fluxo atual de revelação, salvo o visual novo do placar.
- Celular é a superfície principal; a tela compartilhada, se aberta, também deve mostrar o loading, os totais e o destaque do mais votado, sem dados secretos.
- Estilo e animações deste módulo podem acrescentar classes no CSS do app, sem criar um tema paralelo que quebre o casco InkGames (fundo escuro, botões `#175daf`, links `#7EB6FF`).
