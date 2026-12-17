<p align="center"><img src="assets/demo.gif" alt="ARA 1143 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1143 logo" width="120"></p>

# ARA 1143 — Apoio de Audição

**Legendas em primeiro lugar: pontue cada ambiente de comunicação em acessibilidade auditiva e receba um plano de apoio prático — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1143/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1143 · Apoio de Audição oferece suporte prático em audição (família ARA 11xx). Para cada ambiente de comunicação — ruído (0–10), legendas ligadas/desligadas, loop magnético ligado/desligado, iluminação para leitura labial (0–10) e distância de quem fala em metros — ele calcula uma nota transparente de acessibilidade auditiva de 0 a 100, classifica como acessível / parcial / difícil / muito difícil, lista correções práticas por ambiente, ranqueia os ambientes do mais difícil ao mais acessível e consolida um plano de apoio.

Fórmula transparente:

```text
nota = clamp(45 base + 20 legendas + 15 loop magnético + 2 × iluminação
             − 3 × ruído − min(distance_m, 20), 0, 100)
bandas: ≥ 75 acessível · ≥ 55 parcial · ≥ 35 difícil · < 35 muito difícil
```

Códigos de correção prática: `enable_captions`, `hearing_loop`, `reduce_noise`, `improve_lighting`, `sit_closer`, `written_summary`, `visual_alerts`.

- Barra de legenda grande (closed caption) que mostra o ambiente selecionado na tela
- Cartões de ambiente com notas grandes, selos de legenda/loop e barras de acessibilidade
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1143](assets/print.png)

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, zero crates externas)

```bash
./bin/ara1143 demo
./bin/ara1143 support exemplo/ambientes.json   # apelido: apoio
./bin/ara1143 grafico assets/grafico.svg
./bin/ara1143 serve   # http://127.0.0.1:11430
./bin/ara1143 demo --lang pt   # en | pt | es
make check
```

## Demo determinística

Dados fictícios fixos, data de referência 2026-12-17:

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

## Entrada de exemplo

Veja [`exemplo/ambientes.json`](exemplo/ambientes.json) — dados fictícios fixos (data de referência 2026-12-17), totalmente offline. Cada ambiente precisa de `name`, `noise` (0–10), `captions` (bool), `hearing_loop` (bool), `lighting` (0–10) e `distance_m` (0–100).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1143","porta":11430}` |
| GET | `/api/demo` | avaliação da demo determinística |
| POST | `/api/support` | pontua `{"environments":[...]}` (ver entrada de exemplo) |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:11430`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage` (`ara1143-lang`).

## Limites honestos

Isto é apoio prático de acessibilidade e comunicação. **NÃO é aconselhamento médico nem diagnóstico** e não substitui otorrino, fonoaudiólogo, audiologista nem ajuste profissional de aparelho auditivo. **Perda auditiva súbita: procurar atendimento profissional com urgência, no mesmo dia. Zumbido persistente: procurar um profissional.** As notas são um organizador a partir de valores que você fornece, não um exame de audição.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
