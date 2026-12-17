<p align="center"><img src="assets/demo.gif" alt="ARA 1311 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1311 logo" width="120"></p>

# ARA 1311 — Guia de Museus

**Cada sala conta uma história; este guia monta o melhor roteiro por elas para o seu tempo — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1311/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1311 é um guia de museus que conta histórias e monta roteiros de visita. Informe seu tempo disponível, um interesse e as salas do museu (tema, minutos, apelo 0–100, sem degraus ou não, e uma história-destaque por sala) e ele:

- Seleciona as salas por apelo por minuto, com bônus de +25 de apelo quando o tema da sala combina com o seu interesse
- Filtra opcionalmente só salas sem degraus, e diz exatamente por que cada sala ficou de fora (degraus ou tempo)
- Ordena as paradas na ordem da planta, para você caminhar pelo prédio em vez de ziguezaguear por nota
- Mostra minutos totais e restantes, apelo total e a história de cada parada
- Exibe uma planta de salas turquesa clicável (salas do roteiro numeradas, salas de fora tracejadas), trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1311](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1311 demo
./bin/ara1311 route exemplo/museu.json
./bin/ara1311 demo --lang pt        # en | pt | es
./bin/ara1311 grafico assets/grafico.svg
./bin/ara1311 serve   # http://127.0.0.1:13110
make check
```

## Demo determinística

```text
ARA 1311 — Museum Guide (demo, 2026-12-17)
Budget 120 min · interest art · step-free only
1. Atrium of Maps             15 min · appeal  82 · history
   A floor mosaic charts every coastline the museum's founders ever sailed.
2. Maritime Gallery           25 min · appeal  90 · sea
   The lighthouse lens still turns once an hour, exactly as it did in 1911.
3. Print Workshop             20 min · appeal  88 · art *
   A working press prints a fresh poster for whoever turns the crank.
4. Portrait Rooms             30 min · appeal  92 · art *
   Three centuries of faces watch you back; the last room is all mirrors.
5. Ceramic Court              15 min · appeal  68 · craft
   Tiles from forty kilns tile the walls in one continuous blue wave.
Total 105 min · remaining 15 min · 5 stops · appeal 420
Skipped: Clock Tower Stairs (not step-free), Natural Curiosities (over budget), Archive Vault (over budget)
```

## Exemplo de entrada

Veja [`exemplo/museu.json`](exemplo/museu.json) — dados fictícios fixos (data de referência 2026-12-17), totalmente offline:

```json
{"budgetMinutes": 120, "interest": "art", "stepFreeOnly": true,
 "rooms": [{"name": "Print Workshop", "theme": "art", "minutes": 20,
            "appeal": 88, "stepFree": true, "highlight": "A working press…"}]}
```

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1311","porta":13110}` |
| GET | `/api/demo` | roteiro da demo determinística |
| POST | `/api/route` | monta roteiro a partir de `{"budgetMinutes":…,"interest":…,"stepFreeOnly":…,"rooms":[…]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um planejador local de roteiro a partir das salas, minutos e apelo que você fornece — o museu da demo é fictício. Ele não conhece horários reais, fechamentos, filas nem acessibilidade: confirme sempre os horários e o acesso real sem degraus (elevadores, rampas, entradas) no museu de verdade antes de ir.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
