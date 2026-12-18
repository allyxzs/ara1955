# ara1955 · Caderno da Brigada de Cozinha

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Funções, praças e carga do serviço numa régua de comandas.**

## O que faz

Planeja o serviço a partir de clientes, duração e função, capacidade por hora, equipe e participação de cada praça. Calcula demanda, capacidade, carga percentual e estado (ok / cheio / sobrecarregado) por praça, sugere reforço e aponta o gargalo antes da primeira comanda.

## Demo (determinística, offline)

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

Gráfico gerado pela própria ferramenta (`./bin/ara1955 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1955 serve        # http://127.0.0.1:19550
./bin/ara1955 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês por padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1955","porta":19550}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/brigade` | cálculo principal, corpo JSON como `exemplo/brigade.json` |

Todos os endpoints são JSON local; nada sai da sua máquina. O servidor escuta só em 127.0.0.1.

## Testes

```bash
make check
```

Os testes cobrem a matemática de carga, gargalo e sugestões de equipe, erros de validação, a página trilíngue (dicionários EN/PT/ES, seletor, preferência salva) e os três READMEs linkados.

## Privacidade

Local-first: sem contas, sem telemetria, sem chamadas de rede externas, zero dependências (só biblioteca padrão). Seus dados ficam na sua máquina.

## Limites honestos

Ajuda de planejamento apenas: as capacidades são estimativas suas. O serviço real depende do cardápio, dos equipamentos e da experiência da equipe — ajuste com o julgamento do chef. Não escala pessoas nem substitui regras trabalhistas.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
