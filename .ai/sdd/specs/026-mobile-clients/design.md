# SPEC-026: iPadOS e Android; gestos multitouch — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

A casca mobile reusa a ponte e os painéis do desktop, com reconhecedores de gestos e de caneta por plataforma, ciclo de vida que força o flush e integração com o orçamento de memória. As integrações nativas ficam atrás de interfaces.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Pipelines de build, assinatura e distribuição por plataforma | Clientes mobile (Flutter) | TD-001 |
| FR-002 | Reconhecedores de gestos que cedem a vez ao traço de caneta | Clientes mobile (Flutter) | TD-002 |
| FR-003 | Classificação de ponteiros por tipo (caneta, toque) e janela de rejeição | Clientes mobile; `input-engine` | TD-003 |
| FR-004 | Ponte de eventos da SPEC-016 com campos adicionais por plataforma | Clientes mobile; `input-engine` | TD-003 |
| FR-005 | Hooks de ciclo de vida; integração com `on_memory_pressure` | Clientes mobile; `raster-engine` | TD-004 |
| FR-006 | Integrações nativas atrás de uma interface | Clientes mobile (Flutter) | TD-005 |
| NFR-001 | Medição no spike (b) e benchmark contínuo | Clientes mobile | — |
| NFR-002 | Orçamento por plataforma da SPEC-006 | Clientes mobile; `raster-engine` | — |

## 3. Arquitetura

```
Flutter mobile (gestos, caneta, ciclo de vida) ──► ponte ──► core Rust
ciclo de vida: paused ──► flush_pending; pressão de memória ──► on_memory_pressure
```

## 4. Modelo de dados

Tipos de interface em Dart; sem tipos de domínio redefinidos (ponte gerada do core).

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato novo; usa os campos de entrada do `input-engine`. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `input-engine` | Campos de caneta (inclinação, rotação, hover) | Alterado |

## 7. Compatibilidade e migração

Preferências locais versionadas; sem formato novo.

## 8. Decisões técnicas

### TD-001 — Empacotamento
Pipelines por plataforma, com assinatura.

### TD-002 — Gestos
Reconhecedores que cedem à caneta.

### TD-003 — Palm rejection
Classificação por tipo de ponteiro e janela de tempo.

### TD-004 — Entrada de caneta
Campos adicionais na ponte de eventos.

### TD-005 — Ciclo de vida
Flush ao pausar; redução de orçamento sob pressão.

### TD-006 — Integrações nativas
Interface com implementação por plataforma.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Latência de caneta no Android | Matriz de compatibilidade e aparelhos de referência |
