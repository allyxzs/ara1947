# ara1947 · Manioc and Cassava Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Farinha de mandioca, tucupi e preparos de mandioca, prensados com respeito.**

## O que faz

Estima rendimentos de sete preparos de mandioca (farinha, tucupi, goma de tapioca, beiju, maniçoba, polvilho azedo e farofa) a partir de quilos de raízes, com água, tempo, códigos de etapas e alertas explícitos de segurança sobre mandioca brava.

## Demo (determinística, offline)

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

Gráfico gerado pela própria ferramenta (`./bin/ara1947 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1947 serve        # http://127.0.0.1:19470
./bin/ara1947 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1947","porta":19470}` — checagem de saúde |
| `GET /api/demo` | resultado demo determinístico |
| `POST /api/guide` | cálculo principal, corpo JSON como `exemplo/guide.json` |

## Testes

```bash
make check
```

Os testes cobrem cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES, seletor, localStorage) e os três READMEs.

## Privacidade

Tudo roda localmente em 127.0.0.1 com zero dependências: sem chamadas de rede, sem telemetria, sem conta. Suas entradas nunca saem da sua máquina.

## Limites honestos

Rendimentos são aproximados e dependem da variedade. Processar mandioca brava é técnica tradicional crítica de segurança: aprenda com pessoas locais experientes e orientação oficial; nunca prove suco cru nem tucupi/maniçoba mal fervidos.

## Licença

MIT © 2026 allyxzs. Parte da família ARA (19xx · Comida, Sabor & Origens).
