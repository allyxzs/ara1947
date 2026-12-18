# ara1947 · Manioc and Cassava Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Harina de yuca, tucupi y preparaciones de yuca, prensados con respeto.**

## Qué hace

Estima rendimientos de siete preparaciones de yuca (harina, tucupi, goma de tapioca, beiju, maniçoba, almidón agrio y farofa) desde kilos de raíces, con agua, tiempo, códigos de pasos y avisos explícitos de seguridad sobre yuca amarga.

## Demo (determinística, sin conexión)

```bash
./bin/ara1947 demo
./bin/ara1947 guide exemplo/guide.json
```

```json
{
  "preparation": "tucupi",
  "roots_kg": 10,
  "main_yield": 6,
  "yield_unit": "L tucupi",
  "water_l": 0,
  "time_h": 6,
  "boil_min": 240,
  "steps": [
    "peel_and_grate_bitter_roots",
    "press_and_collect_juice",
    "rest_and_separate_starch",
    "boil_long_with_jambu_and_chicoria",
    "season_and_serve_hot"
  ],
  "warnings": [
    "bitter_raw_toxic",
    "learn_locally",
    "long_boil",
    "press_well"
  ]
}
```

![Screenshot](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1947 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1947 serve        # http://127.0.0.1:19470
./bin/ara1947 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1947","porta":19470}` — revisión de salud |
| `GET /api/demo` | resultado demo determinístico |
| `POST /api/guide` | cálculo principal, cuerpo JSON como `exemplo/guide.json` |

## Pruebas

```bash
make check
```

Las pruebas cubren cálculos del núcleo, validación, determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES, selector, localStorage) y los tres README.

## Privacidad

Todo corre localmente en 127.0.0.1 con cero dependencias: sin llamadas de red, sin telemetría, sin cuenta. Tus entradas nunca salen de tu máquina.

## Límites honestos

Los rendimientos son aproximados y dependen de la variedad. Procesar yuca amarga es técnica tradicional crítica de seguridad: aprende con gente local experta y orientación oficial; nunca pruebes jugo crudo ni tucupi/maniçoba mal hervidos.

## Licencia

MIT © 2026 allyxzs. Parte de la familia ARA (19xx · Comida, Sabor y Orígenes).
