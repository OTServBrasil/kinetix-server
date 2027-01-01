# Passe de batalha

Uma temporada de missões que dão pontos, e um caminho de níveis para andar com eles. O jogador vê tudo, abre os baús e gasta os pontos que sobram na janela do passe, no OTClient. O passe vem desligado: ligue quando a sua temporada estiver pronta.

## Os arquivos

| Arquivo | O que tem |
|---|---|
| `battle-pass.toml` | O liga e desliga e o que vale para toda temporada: pontos, quantas missões há de cada categoria, o preço das trocas, a venda de níveis e as armas de treino |
| `seasons/` | Um arquivo por temporada, com as datas, o caminho, as missões, os prêmios e a loja dela |

Mude, salve e abra o servidor de novo. Um valor errado aparece no console com o arquivo e o motivo, e o servidor não abre até ser corrigido.

## Ligar e desligar

Em `battle-pass.toml`, `enabled = true` liga e `enabled = false` desliga. Desligado, nada conta e ninguém perde o que já fez; os dias da temporada continuam passando.

## Criar uma temporada

1. Copie o arquivo da última em `seasons/` e dê a ele o número e o nome novos, como `02-nome.toml`. O nome do arquivo é só para você.
2. Mude `number`, `name`, as missões e os prêmios.
3. Escreva o dia em `first_day`. Sem ele, a temporada é um rascunho e não começa.

Ela começa e termina sozinha, no server save. Pode deixar a próxima pronta antes de a atual acabar; duas não podem ter dias em comum. Não apague as que passaram: ficam como registro de como foram. O console diz, ao abrir, qual está valendo ou qual é a próxima.

| Escreva na temporada | O que é |
|---|---|
| `number` | O número dela, diferente das outras. Numa temporada nova, todos começam do zero |
| `name` | O nome que o jogador lê |
| `first_day` | O dia em que começa, no server save |
| `weeks` | Quantas semanas dura |
| `levels`, `level_points` | Quantos níveis tem o caminho e quantos pontos pede cada um |

| Escreva em `battle-pass.toml` | O que é |
|---|---|
| `[bronze]`, `[silver]`, `[gold]` | Pontos de cada missão e quantas são por semana |
| `[daily]` | O mesmo, por dia |
| `[premium_daily]` | Quantas missões do dia a mais tem quem comprou o Premium |
| `[exercise.regular]`, `[exercise.durable]` | Os itens de treino que um prêmio pode dar. Outro tamanho é só criar outro bloco |
| `[already_owned]` | O que ganha quem já tem a roupa ou a montaria do baú |
| `[level_sale]` `last_weeks` | Em quantas semanas, no fim da temporada, a Store vende níveis. Com `0`, nunca |
| `[exchange]` `prices` | Preço, por nível do personagem, de trocar uma missão: a primeira troca do dia, a segunda... `[0]` dá só a grátis; `[]` não deixa trocar |

As missões de uma semana continuam abertas até o fim da temporada, e quem começa depois recebe as das semanas que passaram. As do dia mudam no server save.

Com a temporada em andamento, não mude `number`, `first_day`, a `key` de uma missão nem os prêmios de níveis que alguém já alcançou.

## Os prêmios

Cada nível pode ter dois baús, o grátis e o Premium:

```toml
[[prize]]
level = 10
free = { prey_wildcards = 1 }
premium = { exercise = "durable" }
```

| Escreva | O que dá |
|---|---|
| `exercise = "regular"` | A arma de treino da vocação. O cavaleiro recebe a da melhor perícia dele |
| `prey_wildcards = 2` | Prey Wildcards |
| `xp_boost_minutes = 60` | Mais tempo do XP Boost de 50% da loja, até 12 horas guardadas |
| `item = { id = 23375, count = 100 }` | Um item para usar direto do Store Inbox, como potions. Não serve para moedas, tokens nem equipamento: o jogador não consegue tirá-los de lá |
| `decoration = 28675` | Um enfeite de casa, no kit |
| `outfit = { male = 1444, female = 1445, addons = 3 }` | Uma roupa |
| `mount = 111` | Uma montaria |

O que é item vai para o Store Inbox. Se não couber, ou se o personagem já tiver Prey Wildcards demais, o baú fica fechado, esperando.

Quando a temporada termina, o que ficou para trás é entregue sozinho na próxima entrada do personagem. O que não couber espera a entrada seguinte. O nível e os pontos de cada temporada ficam guardados no personagem. Por isso não apague o arquivo dela.

## O Premium

É um produto da loja: `Premium Battle Pass`, em `data/systems/store/useful-things.toml`, onde se muda o preço. Só aparece com o passe ligado e só vende durante uma temporada, uma vez por personagem. Quem compra tarde pode abrir também os baús Premium dos níveis que já alcançou.

## Os níveis à venda

São o produto `Battle Pass Level`, no mesmo arquivo da loja do Premium. Só vende nas últimas semanas, e nunca além do fim do caminho.

## A loja do passe

Quem chega ao último nível continua ganhando pontos, e cada um vale na loja da temporada:

```toml
[[shop]]
price = 1_200
gives = { mount = 208 }
```

`price` é em pontos e `gives` aceita o mesmo que um prêmio. Para trazer de volta algo de uma temporada que acabou, acrescente `from_season = 1`, com o número dela: aparece na parte das temporadas passadas. O que sobra de pontos fica para a próxima temporada. Com a temporada em andamento, só acrescente no fim da lista.

## As missões

Cada `[[mission]]` pode ser sorteada para um personagem. Cada categoria precisa de pelo menos uma a mais do que se usa por vez, sem `level`, para sempre haver com o que trocar.

| `goal` | Conta |
|---|---|
| `kill` | Criaturas mortas. Com `class = "dragon"`, só as dessa classe do Bestiário; com `creatures = ["Dragon Lord"]`, só essas |
| `kill-influenced` | Criaturas influenciadas ou fiendish |
| `kill-boss` | Chefes do Bosstiary |
| `finish-bounty` | Tarefas de bounty terminadas |
| `finish-weekly-task` | Tarefas da semana terminadas |
| `train` | Cargas de arma de treino gastas num dummy |

`amount` é a quantidade e `level`, se houver, o nível mínimo para a missão ser sorteada.

Uma criatura conta para quem a feriu e para o grupo que divide experiência com ele. Criaturas invocadas não contam. Quem ainda não tem vocação não participa.
