# Especificação funcional — plataforma de party games

## Objetivo

Produzir uma especificação funcional completa e não ambígua da plataforma multiplayer presencial (rede local, sem contas) e dos três jogos iniciais — Amigos de Merda, Quiplash e Spyfall — incluindo fluxo da sala, fases, transições, regras de vitória/empate/encerramento e comportamento em desconexão e ausência de ação, de forma a permitir implementação posterior sem suposições não documentadas.

## Critérios de aceite

- A experiência geral está especificada: criação de sala, entrada por código ou link, apelidos, lobby, papéis de host, início/fim/reinício de partida, tela compartilhada (Game Screen) versus tela do jogador (Player Screen), incluindo o que cada uma pode e não pode exibir em cada fase.
- Requisitos transversais estão explicitados: servidor como autoridade de estado, ações permitidas por fase, confirmação única, prevenção de duplicatas, privacidade de informações secretas, atualizações em tempo real e retorno após desconexão temporária sem perda de progresso do jogador na partida.
- **Amigos de Merda:** mecânica de rodada documentada e validada em relação à edição de referência; número mínimo/máximo de jogadores; configuração de rodadas pelo host; conjunto de cartas (extensível); regras de pontuação, empate e encerramento da partida definidas ou marcadas como decisão fechada com justificativa; tratamento de jogadores desconectados ou que não votam.
- **Quiplash:** fases de submissão e votação com transições claras; algoritmo de distribuição de perguntas por jogador/rodada definido; algoritmo de pareamento de respostas em disputas definido; pontuação e desempate definidos; anonimato na votação; configuração de rodadas; limites de jogadores; casos de respostas vazias, timeouts e desconexão.
- **Spyfall:** preparação (local, um espião, papéis privados); fase de jogo presencial com papel da app (cronômetro configurável); três vias de encerramento (acusação/votação, palpite do espião, tempo esgotado) com resultado de cada combinação definido, inclusive **erro do espião ao adivinhar**; regras de acusação e votação; múltiplas rodadas e resumo final; desconexão durante rodada.
- Ambiguidades, regras ausentes e casos extremos estão listados em documento de especificação com resolução acordada ou itens abertos claramente rotulados até fechamento.
- Não há decisões de arquitetura, stack, APIs ou modelagem de domínio obrigatórias embutidas na especificação funcional.

## Fora do escopo

- Implementação de código, infraestrutura, escolha de tecnologias ou desenho de APIs.
- Conteúdo final das cartas/perguntas/localizações além do formato e regras de sorteio/reuso.
- Contas de usuário, autenticação, hospedagem na internet ou integrações externas.
- Jogos além dos três listados na primeira versão.
- UI visual, branding e acessibilidade detalhada (salvo o que for necessário para descrever comportamento e informação exibida).
- Testes automatizados e build do projeto (fase de implementação futura).

## Observações

- Uso exclusivo em rede local; cada jogador usa o celular; TV/PC como Game Screen.
- Jogos de referência comercial: respeitar espírito das mecânicas sem copiar conteúdo proprietário; onde a regra original divergir da descrição inicial do usuário, a spec deve registrar a decisão adotada.
- Itens explicitamente **a fechar na spec** antes de implementar: pontuação e desempate em Amigos de Merda; distribuição de perguntas, pareamento, pontos e desempate em Quiplash; consequência de palpite errado do espião em Spyfall; comportamento uniforme quando o host desconecta ou abandona a sala.
- Prioridade de trabalho sugerida: (1) validar mecânicas vs originais, (2) gaps e edge cases, (3) máquinas de estado por jogo, (4) vitória/derrota/empate, (5) desistência/desconexão/ausência de resposta; só então arquitetura e código em tarefas separadas.