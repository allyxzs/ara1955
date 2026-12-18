# ara1955 · Cuaderno de la Brigada de Cocina

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Roles, partidas y carga del servicio en una barra de comandas.**

## Qué hace

Planifica el servicio desde comensales, duración y rol, capacidad por hora, personal y participación de cada partida. Calcula demanda, capacidad, carga porcentual y estado (ok / lleno / sobrecargado) por partida, sugiere refuerzo y señala el cuello de botella antes de la primera comanda.

## Demo (determinista, sin conexión)

```bash
./bin/ara1955 demo
./bin/ara1955 brigade exemplo/brigade.json
```

```json
{
  "covers": 180,
  "service_minutes": 150,
  "tickets_per_15min": 18,
  "bottleneck": "Saute",
  "bottleneck_load_pct": 123.4,
  "overloaded_stations": 1,
  "stations": [
    {
      "name": "Grill",
      "role": "chef de partie",
      "demand": 144,
      "capacity": 225,
      "load_pct": 64,
      "status": "ok",
      "suggested_staff": 2
    },
    {
      "name": "Saute",
      "role": "chef de partie",
      "demand": 108,
      "capacity": 87.5,
      "load_pct": 123.4,
      "status": "overloaded",
      "suggested_staff": 2
    },
    {
      "name": "Garde manger",
      "role": "commis",
      "demand": 90,
      "capacity": 150,
      "load_pct": 60,
      "status": "ok",
      "suggested_staff": 1
    },
    {
      "name": "Pastry",
      "role": "pastry cook",
      "demand": 72,
      "capacity": 75,
      "load_pct": 96,
      "status": "busy",
      "suggested_staff": 1
    },
    {
      "name": "Pass",
      "role": "expediter",
      "demand": 180,
      "capacity": 225,
      "load_pct": 80,
      "status": "ok",
      "suggested_staff": 1
    }
  ]
}
```

![Screenshot](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1955 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1955 serve        # http://127.0.0.1:19550
./bin/ara1955 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1955","porta":19550}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/brigade` | cálculo principal, cuerpo JSON como `exemplo/brigade.json` |

Todos los endpoints son JSON local; nada sale de tu máquina. El servidor escucha solo en 127.0.0.1.

## Pruebas

```bash
make check
```

Las pruebas cubren la matemática de carga, cuello de botella y sugerencias de personal, errores de validación, la página trilingüe (diccionarios EN/PT/ES, selector, preferencia guardada) y los tres README enlazados.

## Privacidad

Local-first: sin cuentas, sin telemetría, sin llamadas de red externas, cero dependencias (solo biblioteca estándar). Tus datos quedan en tu máquina.

## Límites honestos

Solo ayuda de planificación: las capacidades son tus estimaciones. El servicio real depende del menú, el equipo y la experiencia — ajústalo con el criterio del chef. No programa personas ni sustituye normas laborales.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
