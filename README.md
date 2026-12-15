# ARA 699 · Central Suprema de Automações

![Demonstração do planetário: as 99 estrelas da família 6xx piscando sob a cúpula, ao redor do projetor central](assets/demo.gif)

<p align="center"><img src="assets/logo.svg" width="110" alt="Logo do ARA 699: cúpula de planetário com constelação e projetor central"></p>

**O hub final que encerra e conecta toda a família ARA 6xx — 99 agentes sob a cúpula do planetário.**

A família **6xx de Automação & Integrações** fecha aqui: do 600
Orquestrador ao 698 Barramento de Eventos, cada agente vira uma estrela
na cúpula, com nome, função, linguagem e porta no catálogo. A Central
Suprema busca **sem acento** (`automacao` acha "Automações", `ponte`
acha as 16 pontes), mostra as estatísticas da constelação e — só quando
você pede — **sonda de verdade** quem está acordado, falando apenas com
`127.0.0.1:NNN0`. O estado colorido das estrelas é **simulado e
rotulado como simulado**: a cúpula não finge medição que não fez.

É o agente **699**, o último da família: Rust só com a biblioteca
padrão, sem crates externas, local e privado, sem nuvem, sem conta, sem
telemetria.

## O que ele faz

- **Catálogo completo da família 6xx** — os 99 agentes de 600 a 698,
  nome e função lidos dos READMEs de cada um, linguagem pela rotação da
  família (600 Go, 601 TypeScript, 602 Python, 603 Rust…) e porta
  `NNN0` de cada agente.
- **Busca sem acento** — por nome, função, linguagem, número ou porta;
  `automacao` também encontra o plural "Automações".
- **Estatísticas** — total, contagem por linguagem (25 Go, 25
  TypeScript, 25 Python, 24 Rust) e faixa de portas 6000–6980.
- **Estado simulado rotulado** — online/degradado/offline
  determinístico para acender a cúpula, sempre marcado `(simulado)`.
- **Sonda real só localhost, a pedido** — `sondar <número>` faz
  `GET http://127.0.0.1:NNN0/api/health` com timeout curto e recusa
  qualquer número fora de 600–698; nenhum host externo é aceito em
  nenhum caminho do código.

## Demo (saída real, determinística e offline)

```text
$ ./bin/ara699 demo
ARA 699 · Central Suprema de Automações — planetário da família 6xx (demo offline, 2026-12-15)
constelação completa: 99 agentes (600–698), portas 6000–6980 em 127.0.0.1
por linguagem: 25 Go · 25 TypeScript · 25 Python · 24 Rust
estado SIMULADO (não medido): 69 online · 20 degradado · 10 offline
busca sem acento por "ponte":
  602 Ponte de Calendários [Python · porta 6020] — Agendas unificadas sem conflito — a ponte entre o trabalho e a vida, sem sair da sua máquina.
  603 Ponte de Mensagens [Rust · porta 6030] — Caixa única de vários canais — todos os tubos de correio interno desaguando numa caixa só, sem sair da sua…
  618 Ponte GitHub [Python · porta 6180] — Issues, PRs e releases pendurados no quadro da oficina.
  619 Ponte Social [Rust · porta 6190] — Métricas e posts num só lugar — acenda o outdoor da praça e veja seus números rolarem.
  620 Ponte IoT [Go · porta 6200] — Sensores e dispositivos sob o seu teto.
  630 Ponte Bancária [Python · porta 6300] — Extratos e saldos de vários bancos num cofre só — sem mandar seu dinheiro para a nuvem de ninguém.
  … 16 agentes casam com "ponte" no total
sonda real só a pedido e só em 127.0.0.1:NNN0 (comando: sondar <número>)
```

![Print do planetário: cúpula, constelação de 99 agentes e projetor central](assets/print.png)

![Gráfico da constelação e dos agentes por linguagem](assets/grafico.svg)

## Como rodar

Requer Rust/cargo. Sem crates externas: nada é baixado.

```bash
./bin/ara699 demo              # constelação e estado simulado
./bin/ara699 catalogo          # os 99 agentes, um por linha
./bin/ara699 buscar automacao  # busca sem acento
./bin/ara699 sondar 697        # sonda real de 127.0.0.1:6970 (a pedido)
./bin/ara699 grafico assets/grafico.svg
./bin/ara699 serve             # planetário em http://127.0.0.1:6990
./bin/ara699 --version
make check                     # testes + gráfico byte a byte
```

O corpo de exemplo para a busca via API está em `exemplo/busca.json`.

## API (só 127.0.0.1:6990)

| Rota | O que devolve |
|---|---|
| `GET /` | o planetário: cúpula, constelação, busca, sonda e catálogo |
| `GET /api/health` | `{"ok":true,"agente":"ara699","porta":6990}` |
| `GET /api/demo` | linhas da demo |
| `GET /api/catalogo` | os 99 agentes com estado simulado |
| `GET /api/buscar?termo=ponte` · `POST /api/buscar` | busca sem acento |
| `GET /api/agente/697` | um agente do catálogo |
| `POST /api/sondar` | `{"numero":697}` → sonda real só em 127.0.0.1:6970 (422 fora da família) |

## Testes

```bash
cargo test
```

Cobrem o catálogo completo sem buraco (600–698), rotação de linguagens
e portas, estatísticas, busca sem acento (inclusive plural), estado
simulado rotulado, recusa da sonda fora da família, gráfico
determinístico com 99 estrelas, rotas (health/demo/catálogo/busca/
agente/página) e o JSON mínimo. O CI (`.github/workflows/ci.yml`,
ubuntu-24.04) roda testes, demo, busca e o diff do gráfico.

## Privacidade

Local e privado por construção: o servidor escuta só em
`127.0.0.1:6990`, não há CDN, telemetria nem chamada de rede — a única
conexão que este agente faz é a sonda que **você** pede, e ela só fala
com `127.0.0.1` na porta do agente escolhido. O estado exibido na
cúpula é simulado e rotulado; nada aqui mede ou expõe os outros agentes
sem o seu pedido explícito.

## Licença

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
