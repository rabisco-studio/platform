# SPEC-030: Importação de PSD (ADR-016) — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

Um leitor de PSD isolado converte o arquivo em registros de cena e tiles, usando o `ImportReport` da SPEC-013. A tabela de modos de mesclagem e a conversão de cor são testadas; limites e fuzzing protegem contra entrada maliciosa.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Leitor de PSD que produz `NodeRecord` e tiles | `document-engine::interop::psd` | TD-001 |
| FR-002 | Tabela de mapeamento de modos testada | `document-engine::interop::psd` | TD-002 |
| FR-003 | Máscaras como tiles de máscara; conversão de cor | `document-engine::interop::psd` | TD-003 |
| FR-004 | Uso da pré-visualização do PSD; relatório por item | `document-engine::interop::psd` | TD-004 |
| FR-005 | Reuso do `ImportReport` da SPEC-013 | `document-engine::interop` | TD-005 |
| FR-006 | Leitor com limites e erros tipados; fuzzing no CI | `document-engine::interop::psd` | TD-006 |
| NFR-001 | Fuzzing e limites | `document-engine::interop::psd` | — |
| NFR-002 | Leitura por camada em segundo plano | `document-engine::interop::psd` | — |

## 3. Arquitetura

```
PSD (não confiável) ──► leitor com limites ──► registros de cena + tiles ──► ImportReport
conversão de cor (SPEC-015) e mapeamento de modos
```

## 4. Modelo de dados

Mapeamento `PsdBlendMode -> BlendMode` e itens de relatório por recurso não suportado.

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Matriz de fidelidade | `docs/architecture/fidelity-matrix.md` | Ampliada com a seção PSD. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `document-engine` | `interop::psd` | Novo |

## 7. Compatibilidade e migração

Não há formato novo persistido; arquivos PSD são convertidos para o `.rbsc`.

## 8. Decisões técnicas

### TD-001 — Leitor isolado
Módulo próprio, com limites.

### TD-002 — Mapeamento de modos
Tabela testada contra amostras.

### TD-003 — Máscaras e cor
Reuso das SPEC-008 e SPEC-015.

### TD-004 — Pré-visualização embutida
Usada para texto, objetos inteligentes e ajustes.

### TD-005 — Relatório
Estrutura da SPEC-013.

### TD-006 — Fuzzing
Corpus e execução contínua no CI.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Licença da biblioteca PSD | Verificar antes de adotar |
