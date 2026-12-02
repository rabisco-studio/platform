# SPEC-013: Importação e exportação (PNG, JPEG, WebP, ORA, SVG, PDF) — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `document-engine::interop` concentra codecs, relatório e matriz de fidelidade. A exportação usa o render fora da tela e a conversão de cor das SPEC-004 e SPEC-015; a importação usa a conversão de cor e o corte em tiles. Tudo roda em segundo plano sobre um instantâneo.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Decodificadores atrás de uma interface `ImageCodec`; conversão de cor e corte em tiles | `document-engine::interop` | TD-001 |
| FR-002 | Render fora da tela (SPEC-004) da região, conversão de cor (SPEC-015) e codificador | `document-engine::interop` | TD-002 |
| FR-003 | Serializador SVG a partir da árvore; raster embutido como imagem | `document-engine::interop` | TD-003 |
| FR-004 | `ImportReport` com itens por nível de fidelidade | `document-engine::interop` | TD-004 |
| FR-005 | Análise de SVG restrita ao subconjunto da matriz de fidelidade | `document-engine::interop` | TD-005 |
| FR-006 | Empacotamento ZIP com `stack.xml` e PNGs por camada | `document-engine::interop` | TD-006 |
| FR-007 | Gerador de PDF atrás de uma interface própria | `document-engine::interop` | TD-007 |
| FR-008 | Tarefa assíncrona sobre um instantâneo da árvore; sem escrita no documento | `document-engine::interop` | TD-008 |
| NFR-001 | Render por tiles fora da tela e codificação em segundo plano | `document-engine::interop` | — |
| NFR-002 | Decodificação, conversão de cor e corte em tiles por faixa | `document-engine::interop` | — |

## 3. Arquitetura

```
Arquivo ──► ImageCodec / parser SVG ──► conversão de cor ──► tiles ou vetores ──► ImportReport
Documento ──► render fora da tela ──► conversão de cor ──► codificador ──► arquivo
```

## 4. Modelo de dados

```rust
pub enum Fidelity { Preserved, Approximated, Discarded }
pub struct ImportReportItem { pub feature: String, pub fidelity: Fidelity, pub note: String }
pub trait ImageCodec { fn decode(&self, bytes: &[u8]) -> Result<DecodedImage, RabiscoError>; }
```

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Matriz de fidelidade e subconjunto de SVG | `docs/architecture/fidelity-matrix.md` | Novo documento de contrato de produto, definido no design. |
| Mapeamento de modos de mesclagem para ORA | `contracts/document-format/scene.json` | Nenhuma; o mapeamento é testado na conformance (SPEC-001 D-003). |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `document-engine` | `interop` | Novo |

## 7. Compatibilidade e migração

Não há formato novo persistido; arquivos importados são convertidos para o `.rbsc` já definido.

## 8. Decisões técnicas

### TD-001 — Codecs atrás de interface
Cada formato implementa `ImageCodec`; os codecs podem ser trocados.

### TD-002 — Exportação por render
Reusa a SPEC-004 e a SPEC-015; nenhum caminho de render novo.

### TD-003 — Serializador SVG
Gerado da árvore, com raster embutido.

### TD-004 — Relatório
Estrutura única preenchida por todos os importadores.

### TD-005 — Subconjunto de SVG
Definido na matriz de fidelidade; o resto é relatado.

### TD-006 — ORA
ZIP com `stack.xml`; modos mapeados por tabela testada.

### TD-007 — PDF
Gerador isolado; pode ser trocado.

### TD-008 — Segundo plano
Instantâneo da árvore e fila de tarefas com cancelamento.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Subconjunto de SVG mal definido | Matriz de fidelidade revisada pelo PO e pelo arquiteto |
| Cancelamento deixa arquivo parcial | Escrever em arquivo temporário e renomear ao concluir |
