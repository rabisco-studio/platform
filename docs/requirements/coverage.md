<!-- GERADO por tools/sdd/generate.py. NÃO EDITAR. Rode `make docs`. -->

# Cobertura de especificação

Gerado a partir de `requirements-catalog.csv`, `spec-catalog.csv` e das specs escritas. Mostra **quanto do produto está de fato especificado**.

## Resumo

- Requisitos catalogados: **133** (81 RF + 52 RNF)
- Specs no plano: **37**; escritas: **37**; planejadas: **0**
- Requisitos com cobertura em spec escrita: **127** de 133

## Por release

| Release | Requisitos | Cobertos por spec escrita | Specs no plano | Specs escritas |
|---|---|---|---|---|
| R1 | 79 | 73 | 17 | 17 |
| R2 | 32 | 32 | 5 | 5 |
| R3 | 10 | 10 | 3 | 3 |
| R4 | 10 | 10 | 5 | 5 |
| R5 | 2 | 2 | 7 | 7 |

## Por spec

| Spec | Título | Fase | Release | Rigor | Estado | `.status` | FRs | Tarefas | Horas |
|---|---|---|---|---|---|---|---|---|---|
| SPEC-001 | Scene Graph | 1 | R1 | anchored | escrita | requirements:approved | 12 | 10 | 29 |
| SPEC-002 | Formato .rbsc e ciclo de vida do documento | 1 | R1 | anchored | escrita | requirements:approved | 13 | 10 | 34 |
| SPEC-003 | Modelo de operações e Undo/Redo | 1 | R1 | anchored | escrita | requirements:approved | 11 | 9 | 30 |
| SPEC-004 | Render de camadas raster e vetor no mesmo canvas | 1 | R1 | anchored | escrita | requirements:draft | 11 | 14 | 51 |
| SPEC-005 | Pincéis e pintura raster | 2 | R1 | anchored | escrita | requirements:draft | 12 | 9 | 28 |
| SPEC-006 | Tiles e orçamento de memória | 2 | R1 | anchored | escrita | requirements:draft | 10 | 12 | 40 |
| SPEC-007 | Seleção e transformação de regiões | 2 | R1 | spec-first | escrita | requirements:draft | 7 | 9 | 30 |
| SPEC-008 | Máscaras raster, transparência e máscaras de grupo | 2 | R1 | spec-first | escrita | requirements:draft | 7 | 7 | 23 |
| SPEC-009 | Paths, Bézier, preenchimentos e transformação | 3 | R1 | spec-first | escrita | requirements:draft | 7 | 8 | 28 |
| SPEC-010 | Formas, contornos e operações booleanas | 3 | R1 | spec-first | escrita | requirements:draft | 6 | 6 | 20 |
| SPEC-011 | Texto vetorial editável | 3 | R1 | spec-first | escrita | requirements:draft | 6 | 7 | 24 |
| SPEC-012 | Composição híbrida: grupos, ordem, pranchetas, não destrutivo, vetor para raster | 4 | R1 | anchored | escrita | requirements:draft | 8 | 9 | 32 |
| SPEC-013 | Importação e exportação | 4 | R1 | anchored | escrita | requirements:draft | 8 | 9 | 34 |
| SPEC-014 | Filtros e ajustes básicos | 4 | R1 | spec-first | escrita | requirements:draft | 5 | 5 | 18 |
| SPEC-015 | Pipeline de cor e perfis | 1 | R1 | anchored | escrita | requirements:draft | 9 | 9 | 31 |
| SPEC-016 | Interface desktop | 4 | R1 | spec-first | escrita | requirements:draft | 9 | 10 | 35 |
| SPEC-017 | Mistura de cores básica | 2 | R1 | spec-first | escrita | requirements:draft | 4 | 5 | 16 |
| SPEC-018 | Identidade e autenticação | 5 | R2 | anchored | escrita | requirements:draft | 9 | 10 | 35 |
| SPEC-019 | Documentos, biblioteca, versões, quotas e backup na nuvem | 5 | R2 | anchored | escrita | requirements:draft | 9 | 8 | 28 |
| SPEC-020 | Upload e download por URLs pré-assinadas | 5 | R2 | anchored | escrita | requirements:draft | 7 | 8 | 26 |
| SPEC-021 | Protocolo de sincronização | 5 | R2 | anchored | escrita | requirements:draft | 9 | 9 | 33 |
| SPEC-022 | Fundação do backend: segurança, observabilidade, privacidade, escalabilidade | 5 | R2 | anchored | escrita | requirements:draft | 10 | 9 | 34 |
| SPEC-023 | Compartilhamento e permissões | 6 | R3 | anchored | escrita | requirements:draft | 9 | 7 | 26 |
| SPEC-024 | Colaboração em tempo real | 6 | R3 | anchored | escrita | requirements:draft | 8 | 8 | 29 |
| SPEC-025 | Comentários e revisão | 6 | R3 | spec-first | escrita | requirements:draft | 5 | 4 | 13 |
| SPEC-026 | iPadOS e Android; gestos multitouch | 7 | R4 | spec-first | escrita | requirements:draft | 6 | 5 | 19 |
| SPEC-027 | Cliente web | 7 | R4 | anchored | escrita | requirements:draft | 8 | 9 | 30 |
| SPEC-028 | Interface responsiva entre dispositivos | 7 | R4 | spec-first | escrita | requirements:draft | 6 | 5 | 15 |
| SPEC-029 | Plugins WASM | 8 | R5 | anchored | escrita | requirements:draft | 8 | 9 | 33 |
| SPEC-030 | Importação de PSD | 8 | R5 | anchored | escrita | requirements:draft | 6 | 6 | 22 |
| SPEC-031 | CMYK | 8 | R5 | anchored | escrita | requirements:draft | 6 | 5 | 18 |
| SPEC-032 | Editor de pincéis e mistura úmida | 8 | R5 | spec-first | escrita | requirements:draft | 5 | 6 | 20 |
| SPEC-033 | Filtros avançados | 8 | R5 | spec-first | escrita | requirements:draft | 4 | 5 | 19 |
| SPEC-034 | Vetorização de raster | 8 | R5 | spec-first | escrita | requirements:draft | 5 | 6 | 20 |
| SPEC-035 | Tipografia avançada | 8 | R5 | spec-first | escrita | requirements:draft | 5 | 5 | 18 |
| SPEC-036 | Painéis personalizáveis | 7 | R4 | spec-first | escrita | requirements:draft | 4 | 4 | 13 |
| SPEC-037 | Acessibilidade e internacionalização | 7 | R4 | spec-first | escrita | requirements:draft | 6 | 5 | 17 |

## Requisitos Must do R1 ainda sem spec escrita

| Requisito | Spec dona | Descrição |
|---|---|---|
| RNF-02.3 | SPEC-002 | Não depender da nuvem para abrir documentos locais |
| RNF-03.6 | SPEC-005 | Suportar mouse, touchscreen e canetas digitais |
| RNF-03.7 | SPEC-005 | Suportar mesas digitalizadoras e canetas das principais marcas pelas APIs de ent |
