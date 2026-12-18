<p align="center"><img src="assets/demo.gif" alt="ARA 1931 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1931 logo" width="120"></p>

# ARA 1931 — Laboratório de Sorvete Artesanal

**Proporções da base, equilíbrio de gordura e açúcar e plano de batimento — um laboratório gelado só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1931/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1931 formula a base do sorvete por estilo (gelato, creme francês, americano, sorbet): gramas de creme, leite, açúcar, gema e estabilizante para o seu lote, percentuais estimados de gordura e açúcar, rendimento em bolas e tempos de batimento/maturação, com sabores escalados ao lote.

- Interface escura premium única: casquinha com bolas e redemoinhos
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código
- Proporções por estilo com checagem de gordura/açúcar
- Sabores escalados por lote

## Interface

![ARA 1931](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1931 demo
./bin/ara1931 churn exemplo/sorvete.json
./bin/ara1931 grafico assets/grafico.svg
./bin/ara1931 serve   # http://127.0.0.1:19310
make check
```

## Demo determinística

```text
ARA 1931 — Ice Cream Churn Lab (demo, 2026-12-18)
gelato · pistachio · 1000 ml batch · fat 9.2% · sugar 16.0% · 12 scoops
cream                                 180 g  
milk                                  530 g  
sugar                                 170 g  
egg yolk                               60 g  
skim milk powder                       40 g  
stabilizer                              3 g  
pistachio paste (pistachio)            80 g  blend into warm base; a pinch of salt
churn 25 min · ripen 12 h · overrun ~25%
! Custard base: cook to 82-84 C, chill fast, ripen overnight.
```

## Exemplo de entrada

[`exemplo/sorvete.json`](exemplo/sorvete.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1931","porta":19310}` — verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/churn` | análise principal (corpo JSON) |

## Testes

```bash
make check
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:19310`, sem rede externa, sem CDN, sem telemetria. Seus dados nunca saem da sua máquina.

## Limites honestos

Limites honestos: os percentuais são estimativas de composição típica dos ingredientes; pasteurize bases com gema corretamente e siga o manual da sorveteira e as orientações de segurança alimentar para laticínios e ovos.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
