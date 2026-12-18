<p align="center"><img src="assets/demo.gif" alt="ARA 1931 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1931 logo" width="120"></p>

# ARA 1931 — Laboratorio de Helado Artesanal

**Proporciones de la base, equilibrio de grasa y azúcar y plan de batido — un laboratorio frío solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1931/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1931 formula la base del helado por estilo (gelato, crema francesa, americano, sorbete): gramos de crema, leche, azúcar, yema y estabilizante para tu lote, porcentajes estimados de grasa y azúcar, rendimiento en bolas y tiempos de batido/maduración, con sabores escalados al lote.

- Interfaz oscura premium única: cono con bolas y remolinos
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG del propio código
- Proporciones por estilo con control de grasa/azúcar
- Sabores escalados por lote

## Interfaz

![ARA 1931](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1931 demo
./bin/ara1931 churn exemplo/sorvete.json
./bin/ara1931 grafico assets/grafico.svg
./bin/ara1931 serve   # http://127.0.0.1:19310
make check
```

## Demo determinista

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

## Ejemplo de entrada

[`exemplo/sorvete.json`](exemplo/sorvete.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1931","porta":19310}` — comprobación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/churn` | análisis principal (cuerpo JSON) |

## Pruebas

```bash
make check
```

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:19310`, sin red externa, sin CDN, sin telemetría. Tus datos nunca salen de tu máquina.

## Límites honestos

Límites honestos: los porcentajes son estimaciones de composición típica de los ingredientes; pasteuriza bien las bases con yema y sigue el manual de la heladera y la guía de seguridad alimentaria para lácteos y huevos.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
