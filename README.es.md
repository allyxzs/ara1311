<p align="center"><img src="assets/demo.gif" alt="ARA 1311 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1311 logo" width="120"></p>

# ARA 1311 — Guía de Museos

**Cada sala cuenta una historia; esta guía arma la mejor ruta por ellas para tu tiempo — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1311/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1311 es una guía de museos que cuenta historias y arma rutas de visita. Indica tu tiempo disponible, un interés y las salas del museo (tema, minutos, atractivo 0–100, sin escalones o no, y una historia destacada por sala) y la guía:

- Selecciona las salas por atractivo por minuto, con un bono de +25 de atractivo cuando el tema de la sala coincide con tu interés
- Filtra opcionalmente solo salas sin escalones, y dice exactamente por qué cada sala quedó fuera (escalones o tiempo)
- Ordena las paradas en el orden del plano, para caminar por el edificio en vez de zigzaguear por nota
- Muestra minutos totales y restantes, atractivo total y la historia de cada parada
- Muestra un plano de salas turquesa clicable (salas de la ruta numeradas, salas fuera con borde discontinuo), trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1311](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1311 demo
./bin/ara1311 route exemplo/museu.json
./bin/ara1311 demo --lang pt        # en | pt | es
./bin/ara1311 grafico assets/grafico.svg
./bin/ara1311 serve   # http://127.0.0.1:13110
make check
```

## Demo determinista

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

## Ejemplo de entrada

Mira [`exemplo/museu.json`](exemplo/museu.json) — datos ficticios fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```json
{"budgetMinutes": 120, "interest": "art", "stepFreeOnly": true,
 "rooms": [{"name": "Print Workshop", "theme": "art", "minutes": 20,
            "appeal": 88, "stepFree": true, "highlight": "A working press…"}]}
```

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1311","porta":13110}` |
| GET | `/api/demo` | ruta de la demo determinista |
| POST | `/api/route` | arma la ruta desde `{"budgetMinutes":…,"interest":…,"stepFreeOnly":…,"rooms":[…]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un planificador local de rutas a partir de las salas, minutos y atractivo que aportas — el museo de la demo es ficticio. No conoce horarios reales, cierres, filas ni accesibilidad: confirma siempre los horarios y el acceso real sin escalones (ascensores, rampas, entradas) en el museo real antes de ir.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
