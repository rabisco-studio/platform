# SPEC-028: Interface responsiva entre dispositivos — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

Uma biblioteca de componentes e tokens define faixas de largura, padrões de painel e modos de entrada. As interfaces desktop, mobile e web a consomem; o estado de domínio vem sempre do core.

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | Faixas de largura e layouts por faixa | Biblioteca de interface compartilhada | TD-001 |
| FR-002 | Padrões de painel adaptativos | Biblioteca de interface compartilhada | TD-002 |
| FR-003 | Tokens de tamanho por modo de entrada; áreas seguras | Biblioteca de interface compartilhada | TD-003 |
| FR-004 | Layout recalculado sem recriar o estado | Biblioteca de interface compartilhada | TD-004 |
| FR-005 | Detecção do último modo de entrada usado | Biblioteca de interface compartilhada | TD-005 |
| FR-006 | Pacote de componentes e tokens | Biblioteca de interface compartilhada | TD-006 |
| NFR-001 | Layout sem reconstrução do estado | Biblioteca de interface compartilhada | — |

## 3. Arquitetura

```
Tokens + componentes ──► desktop, mobile, web
faixa de largura ──► padrão de painel (coluna, gaveta, folha)
```

## 4. Modelo de dados

Tokens de design e faixas de largura em Dart (e equivalente na web).

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| — | — | Nenhum contrato público. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| — | Camada de interface; nenhum crate Rust | Novo (cliente) |

## 7. Compatibilidade e migração

Tokens versionados com a biblioteca.

## 8. Decisões técnicas

### TD-001 — Faixas de largura
Compacto, médio e expandido.

### TD-002 — Painéis adaptativos
Coluna, gaveta e folha inferior.

### TD-003 — Alvos de toque
44 pontos e áreas seguras.

### TD-004 — Estado preservado
Layout recalculado sem recriar o estado.

### TD-005 — Modos de entrada
Detecção do último ponteiro usado.

### TD-006 — Biblioteca compartilhada
Componentes e tokens únicos.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Divergência entre plataformas | Testes visuais compartilhados |
