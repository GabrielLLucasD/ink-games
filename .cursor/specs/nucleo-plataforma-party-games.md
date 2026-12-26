# Núcleo da plataforma de party games

## Objetivo

Implementar o núcleo da plataforma em Rust, com frontend em Leptos e um único artefato de deploy para uma instância barata da DigitalOcean, de modo que a homepage, as salas, o lobby, a sessão dos jogadores, o WebSocket, a persistência e o ciclo de vida da partida fiquem no core, e cada jogo — atual ou futuro — entre só como um módulo com front e back próprios, compartilhando apenas esse núcleo.

## Critérios de aceite

- O projeto gera um único artefato executável que serve a homepage, os assets do frontend Leptos, a API HTTP e o WebSocket no mesmo processo e no mesmo domínio.
- A homepage lista os jogos registrados no núcleo e oferece um caminho para cada um; incluir um jogo novo não exige alterar a lógica interna do core além do registro do módulo.
- Cada jogo é um módulo desacoplado, com backend e frontend próprios; o módulo usa o core para sala, jogadores, host, fases genéricas da plataforma, mensagens em tempo real e persistência, e não depende de outro jogo.
- O core cobre o fluxo compartilhado da plataforma: criar sala e tornar-se host, entrar por código ou link, escolher apelido, lobby, início da partida pelo host, tela compartilhada e tela do jogador, resultados finais da partida, nova partida ou encerramento da sala pelo host.
- O servidor é a autoridade do estado: ações só são aceitas na fase permitida, confirmações valem uma vez e votos ou respostas duplicadas são recusados no núcleo quando a ação for genérica da plataforma; o módulo do jogo aplica a mesma regra às ações específicas dele.
- O WebSocket entrega atualizações em tempo real à tela compartilhada e às telas dos jogadores; a visão pública nunca inclui informação secreta de um jogador, e cada jogador recebe só o estado privado e as ações disponíveis para ele naquele momento.
- Salas, jogadores, papéis de host e o andamento da partida ficam em SQLite no disco local; uma desconexão temporária permite voltar à mesma sala e ao mesmo progresso enquanto o registro existir; reinício do processo não apaga esse estado persistido.
- O host consegue iniciar, encerrar e reiniciar partidas pelo fluxo do núcleo; ao terminar uma partida, a plataforma apresenta a tela de resultados fornecida pelo módulo do jogo.
- O consumo de CPU, memória e disco permanece adequado a uma instância barata da DigitalOcean com um processo, SQLite local e um número pequeno de salas simultâneas de festa.
- Testes unitários cobrem o comportamento desta tarefa.
- O build do projeto funciona e todos os testes passam sem erros.

## Fora do escopo

- Implementar as regras, fases, pontuação, cartas, perguntas ou telas de Amigos de Merda, Quiplash e Spyfall.
- Fechar as regras funcionais ainda abertas desses três jogos.
- Publicar o frontend na Cloudflare Pages ou manter front e API em hosts separados.
- Contas de usuário, login, ranking global entre festas ou qualquer persistência além do necessário para salas e partidas.
- Escalabilidade horizontal, vários processos ou vários droplets.
- Conteúdo final de cartas, perguntas e localizações.
- Aplicativo nativo; o cliente é o site Leptos no navegador do celular e da tela compartilhada.

## Observações

- Stack fechada nesta conversa: backend e frontend em Rust, frontend em Leptos, WebSocket para tempo real, SQLite no disco local, um único artefato na DigitalOcean.
- A ideia original de uso só em rede local fica substituída por este deploy: os jogadores abrem o site publicado e o site fala com a API e o WebSocket do mesmo artefato.
- SQLite é adequado aqui porque há um processo e um droplet; o arquivo deve ficar no disco local da instância, não em volume de rede compartilhado. Backup e recriação do droplet não fazem parte desta tarefa, mas o caminho do arquivo precisa ser configurável para o deploy.
- O contrato funcional em `.cursor/specs/especificacao-funcional-party-games.md` continua valendo para o comportamento da plataforma e dos jogos; este contrato implementa só o núcleo compartilhado.
- Política ainda aberta, a não inventar regras de jogo para resolver: o que ocorre se o host abandonar a sala de vez. Desconexão temporária do host ou de um jogador deve preservar a sala e permitir retorno.
- Jogos futuros devem registrar-se no núcleo com identificador, nome, rota e pontos de extensão de backend e frontend; o core não deve conter `if` ou ramificações específicas de um jogo.
