<p align="center"><img src="assets/demo.gif" alt="ARA 1143 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1143 logo" width="120"></p>

# ARA 1143 — Apoyo Auditivo

**Subtítulos en primer lugar: puntúa cada entorno de comunicación en accesibilidad auditiva y recibe un plan de apoyo práctico — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1143/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1143 · Apoio de Audição ofrece apoyo práctico en audición (familia ARA 11xx). Para cada entorno de comunicación — ruido (0–10), subtítulos activados/desactivados, bucle magnético activado/desactivado, iluminación para la lectura labial (0–10) y distancia a quien habla en metros — calcula una nota transparente de accesibilidad auditiva de 0 a 100, la clasifica como accesible / parcial / difícil / muy difícil, enumera correcciones prácticas por entorno, ordena los entornos del más difícil al más accesible y consolida un plan de apoyo.

Fórmula transparente:

```text
nota = clamp(45 base + 20 subtítulos + 15 bucle magnético + 2 × iluminación
             − 3 × ruido − min(distance_m, 20), 0, 100)
bandas: ≥ 75 accesible · ≥ 55 parcial · ≥ 35 difícil · < 35 muy difícil
```

Códigos de corrección práctica: `enable_captions`, `hearing_loop`, `reduce_noise`, `improve_lighting`, `sit_closer`, `written_summary`, `visual_alerts`.

- Barra grande de subtítulos (closed caption) que muestra el entorno seleccionado en pantalla
- Tarjetas de entorno con notas grandes, sellos de subtítulos/bucle y barras de accesibilidad
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1143](assets/print.png)

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, cero crates externas)

```bash
./bin/ara1143 demo
./bin/ara1143 support exemplo/ambientes.json   # alias: apoio
./bin/ara1143 grafico assets/grafico.svg
./bin/ara1143 serve   # http://127.0.0.1:11430
./bin/ara1143 demo --lang pt   # en | pt | es
make check
```

## Demo determinista

Datos ficticios fijos, fecha de referencia 2026-12-17:

```text
ARA 1143 — Hearing Support (demo, 2026-12-17)
[CC] score = 45 + 20 captions + 15 hearing loop + 2*lighting - 3*noise - min(distance_m, 20), clamped 0-100
- Busy cafe        score  26.0 very_difficult  noise 9.0 captions false loop false lighting 5.0 distance 2.0m -> enable_captions, hearing_loop, reduce_noise, improve_lighting, written_summary, visual_alerts
- Family dinner    score  34.5 very_difficult  noise 7.0 captions false loop false lighting 6.0 distance 1.5m -> enable_captions, hearing_loop, reduce_noise, written_summary, visual_alerts
- Office meeting   score  41.0 difficult       noise 5.0 captions false loop false lighting 7.0 distance 3.0m -> enable_captions, hearing_loop, written_summary
- Cinema           score  53.0 difficult       noise 2.0 captions true loop false lighting 3.0 distance 12.0m -> improve_lighting, sit_closer, written_summary
- Lecture hall     score  78.0 accessible      noise 4.0 captions true loop true lighting 9.0 distance 8.0m -> sit_closer
- Classroom A      score  83.0 accessible      noise 3.0 captions true loop true lighting 8.0 distance 4.0m -> ok
6 environments · mean score 52.58 · 2 accessible · 4 difficult or worse · worst Busy cafe · best Classroom A
support plan: written_summary x4, enable_captions x3, hearing_loop x3, reduce_noise x2, improve_lighting x2, sit_closer x2, visual_alerts x2
Honest limits: practical accessibility/communication support, NOT medical advice or a diagnosis; it does not replace an ENT doctor, a speech-language therapist, an audiologist or professional hearing-aid fitting. Sudden hearing loss: seek professional care urgently, on the same day. Persistent tinnitus: see a professional.
```

## Entrada de ejemplo

Mira [`exemplo/ambientes.json`](exemplo/ambientes.json) — datos ficticios fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada entorno necesita `name`, `noise` (0–10), `captions` (bool), `hearing_loop` (bool), `lighting` (0–10) y `distance_m` (0–100).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1143","porta":11430}` |
| GET | `/api/demo` | evaluación de la demo determinista |
| POST | `/api/support` | puntúa `{"environments":[...]}` (ver entrada de ejemplo) |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:11430`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage` (`ara1143-lang`).

## Límites honestos

Esto es apoyo práctico de accesibilidad y comunicación. **NO es consejo médico ni diagnóstico** y no sustituye al otorrino, al logopeda, al audiólogo ni al ajuste profesional del audífono. **Pérdida auditiva súbita: buscar atención profesional con urgencia, el mismo día. Tinnitus persistente: consultar a un profesional.** Las notas son un organizador a partir de valores que aportas, no una prueba de audición.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
