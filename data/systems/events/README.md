# Eventos do ano

Fins de semana de bônus e festas, com as datas de cada um, em `events.toml`. Mude, salve e abra o servidor de novo. Um valor errado aparece no console com o nome do evento e o motivo, e o servidor não abre até ser corrigido.

Os bônus começam e acabam sozinhos, sem reiniciar. As festas que têm script (Natal, Halloween...) preparam o mundo quando o servidor abre: as novidades delas aparecem na primeira vez que ele abrir depois da data.

## Criar um evento

```toml
[[event]]
name = "Fim de semana do meu servidor"
description = "Experiência em dobro."
experience = 200
days = [["2027-03-12", "2027-03-15"]]
```

`days` vai do server save do primeiro dia até o do último: aqui, de sexta até a manhã de segunda. Para repetir, acrescente outros pares.

Para algumas horas por dia, use `hours`. Aí o último dia também conta:

```toml
hours = ["18:00", "22:00"]
```

| Bônus | 100 é o normal |
|---|---|
| `experience`, `skill` | Experiência; treino, também de magia |
| `loot`, `boss_loot` | Chance de itens dos monstros; dos chefes com prêmio para cada um |
| `births` | 200: monstros voltam na metade do tempo |
| `boss_wait` | 50: metade da espera para enfrentar o chefe de novo |

| Outros bônus | |
|---|---|
| `forge = 20` | Pontos a mais na chance de fusão |
| `double_bestiary`, `double_bosstiary` | `true`: cada morte conta em dobro |
| `fast_exercise` | `true`: armas de treino duas vezes mais rápidas |

Dois eventos deste arquivo no mesmo dia se juntam: na experiência os bônus se somam (200 com 150 dá 2,5 vezes), nos outros se multiplicam. Se os dois têm o mesmo número, ele conta uma vez.

`kind` (`"bonus"`, `"special"`, `"seasonal"`), `priority` e `colors` só mudam como o calendário do cliente mostra o evento.

## O calendário do cliente

Quem envia os eventos para o cliente é o site, no login. Ponha no `config.toml` onde o site lê o arquivo dele, e o servidor o escreve cada vez que abre:

```toml
[world]
festivals_for_website = "caminho/events.json"
```

Para desligar todos os eventos: `festivals = false`, também em `[world]`.

## Nos seus scripts

```lua
world.has_event("Halloween") -- acontece agora?
world.event_bonus("experience") -- 200 quando está em dobro

-- Mais experiência por cima dos eventos, até você acabar com ela pelo nome:
world.give_experience("minha festa", { percent = 150 })
world.give_experience("noite dos dragões", { percent = 200, premium = true, monsters = { "Dragon" } })
world.end_experience("minha festa")

world.strengthen_potions(133) -- poções 33% mais fortes
world.favor_parties("minha festa", 10) -- 10% a mais na experiência dividida; 0 acaba
```

Os NPCs usam `Game.hasEvent` e `Game.getEventBonus`.

## As festas com script

| Arquivo | O que tem |
|---|---|
| `parties.toml` | Os números de cada festa: quantas uvas, bolos ou bebês o mundo precisa juntar, chances e prêmios. As quantidades são as oficiais, para um mundo cheio: baixe se o seu tem menos gente |
| `mini-changes.toml` | A chance de cada mudança do dia: portão de fúria, Yasir, Nightmare Isles, nômades, elefantes, ninho de aranhas, assalto ao banco, enchentes, vulcão e as outras. Com `0`, ela não vem. O que cada uma faz está em `data/scripts/world/` |

O que acontece em cada festa está em `data/scripts/events/`, um arquivo por festa. Para criar a sua, com uma meta do mundo inteiro e prêmio, veja `data/lib/events/world_quest.lua`; o `bewitched.lua` é um bom exemplo.
