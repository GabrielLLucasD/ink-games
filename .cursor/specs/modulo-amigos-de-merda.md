# Módulo Amigos de Merda

## Objetivo

Implementar o jogo Amigos de Merda como módulo desacoplado da plataforma existente: reutilizar sala, lobby, anfitrião, sessão, WebSocket e persistência do núcleo; acrescentar votação, placar, baralho de perguntas no SQLite com API interna autenticada, e telas Leptos em que o celular de cada jogador basta para jogar, com a tela compartilhada apenas opcional.

## Critérios de aceite

- O jogo registra-se no núcleo (`id`, nome, rota, `GameModule` e UI) sem ramificações específicas de Amigos de Merda dentro de `party-core`; reutiliza criar/entrar sala, apelido, lobby, host e ciclo de vida da plataforma (RF01 a RF05 e RF19 pelo core). Mínimo 3 e máximo 16 jogadores; o anfitrião joga como os demais.
- No lobby, o anfitrião escolhe a quantidade de rodadas entre 10 e 50, com padrão 10 já selecionado, antes de iniciar. A partida só começa se o SQLite tiver pelo menos essa quantidade de perguntas ainda não usadas nesta sala.
- Cada rodada sorteia uma pergunta ainda não usada na sala, exibida no celular de todos e na tela compartilhada se estiver aberta. Pergunta já usada não volta enquanto a sala existir (RF06, RF07).
- Votação: um voto por jogador por rodada, sem voto em si mesmo, sem alterar depois de confirmar. Votos individuais nunca aparecem para outros jogadores, nem após a revelação. Depois de confirmar, o celular de quem votou só informa que o voto foi registrado, sem repetir o alvo (RF08 a RF10).
- Enquanto a votação está aberta, o público mostra só quem já votou e quem está pendente, sem a escolha. A etapa fecha sozinha quando todos os jogadores da sala votaram, ou quando o anfitrião encerra a votação, inclusive se ninguém votou. Desconectado permanece pendente e pode votar se voltar a tempo (RF11, RF12).
- Se o anfitrião encerrar a votação sem nenhum voto, a revelação mostra zero votos para todos, ninguém lidera a rodada, o placar não muda, e ele pode avançar.
- Na revelação: totais de votos da rodada, destaque de quem liderou a rodada (todos em empate), placar acumulado (1 ponto por voto recebido) e classificação. Empate no placar permanece empate (RF13 a RF15).
- O anfitrião avança para a próxima rodada após a revelação. Ao completar as rodadas configuradas, a partida vai ao resultado final. O anfitrião pode encerrar a partida a qualquer momento (RF16, RF17).
- Se o anfitrião encerrar a partida com a votação ainda aberta, só entram no placar as rodadas já reveladas; a votação aberta é descartada e a pergunta dessa rodada conta como usada.
- Resultado final: classificação, pontos/votos totais e destaque dos vencedores (todos empatados em primeiro). Nova partida na mesma sala com os mesmos participantes não reutiliza perguntas já usadas nessa sala (RF18, RF19).
- Celular é a superfície principal: pergunta, pendentes, revelação, placar, ações de voto e, para o anfitrião, encerrar votação, próxima rodada e encerrar partida. A rota de tela compartilhada continua sem dados secretos, só o público.
- Perguntas no SQLite. API interna para cadastrar uma lista, listar e excluir por id, protegida pelo header `x-api-token` igual à variável de ambiente `X_API_TOKEN` do deploy. Sem token configurado, as rotas recusam o acesso. Ao terminar uma partida, persistir os ids usados numa coluna em string separada por vírgula, acumulando o histórico da sala.
- Se, no avanço de rodada, não houver pergunta restante, a partida encerra e mostra o placar. O início já bloqueia quando não há perguntas suficientes para todas as rodadas configuradas.
- Testes unitários cobrem o comportamento desta tarefa.
- O build do projeto funciona e todos os testes passam sem erros.

## Fora do escopo

- Implementar Quiplash, Spyfall ou outros jogos.
- Copiar texto de cartas de edição comercial; o conteúdo das ~150 perguntas entra pela API, não precisa vir embutido no código.
- Reabrir votação encerrada, voto em si, alteração de voto, ou revelar quem votou em quem.
- Cartas especiais, pontuação extra ou desempate de edição física.
- Contas de usuário, painel admin visual, ou autenticação além do `x-api-token` nas rotas internas de perguntas.
- Exigir TV ou alterar o deploy único na DigitalOcean.

## Observações

- Extensão mínima e genérica do núcleo é permitida só se faltar um gancho para o anfitrião gravar configurações da partida no lobby (número de rodadas) e passá-las a `start`, sem `if` de jogo no core.
- Encerrar votação é ação do módulo, distinta de encerrar a partida no núcleo. O anfitrião pode encerrar a votação mesmo sem ter votado.
- Histórico de perguntas é por sala, acumulado até a sala ser encerrada. Fechar a sala zera o contexto para um grupo novo. Durante a partida, as perguntas já sorteadas ficam no estado da partida para sobreviver a reinício do processo.
- Rotas internas não aparecem na homepage.
- A duração da partida é o número de rodadas escolhido no lobby, não um cronômetro.
- Desconexão temporária segue o núcleo. Abandono permanente do anfitrião continua sem regra nova neste módulo.
