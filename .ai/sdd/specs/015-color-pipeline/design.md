# SPEC-015: Pipeline de cor e perfis — Design

**Status:** design:draft (rascunho antecipado; não vinculante até requirements:approved)
**Requisitos:** `requirements.md`

---

## 1. Resumo executivo

O `color-engine` é um crate puro (sem GPU e sem UI) que concentra perfis ICC, conversões e a definição do formato de pixel. Ele esconde a biblioteca de cor atrás do trait `ColorTransformer`. O documento declara o espaço de trabalho; as bordas (importação, exibição e exportação) convertem; o interior (pincéis, mesclagem) trabalha sempre no espaço declarado (P-08).

## 2. Mapeamento de Requisitos

| FR/NFR | Decisão de design | Crate/módulo | TD |
|--------|-------------------|-------------|-----|
| FR-001 | `WorkingSpace` com `IccProfile` e tipo (sRGB ou Display P3); `DocumentMeta` (SPEC-001) o referencia | `color-engine::space` | TD-001 |
| FR-002 | `PixelFormat` (`Rgba8Premul`, `Rgba16Premul`) e funções de pré-multiplicação com arredondamento definido | `color-engine::pixel` | TD-002 |
| FR-003 | `BlendSpace` (`Perceptual`, `Linear`) e tabelas de curva (sRGB para linear e inverso) | `color-engine::blend_space` | TD-003 |
| FR-004 | `import_convert(image, profile, working)` devolve `ImportColorReport` | `color-engine::convert` | TD-004 |
| FR-005 | `export_convert(tile, working, target)` com recorte determinístico do gamut | `color-engine::convert` | TD-004 |
| FR-006 | `DisplayTransform` (matriz 3×3 e curvas) calculado a partir do perfil do monitor | `color-engine::display` | TD-005 |
| FR-007 | Trait `ColorTransformer` com duas implementações atrás de feature flags (`moxcms`, `lcms2`) | `color-engine::backend` | TD-006 |
| FR-008 | `assign_profile` (só metadados) e `convert_profile` (recalcula tiles); ambos viram operações do `history-engine` (SPEC-003) | `color-engine::convert` | TD-004 |
| FR-009 | `convert_depth(tile, target)` com relatório de perda | `color-engine::pixel` | TD-002 |
| NFR-001 | Tolerância verificada nos golden images da SPEC-004 em duas GPUs | `render-engine` (SPEC-004) | — |
| NFR-002 | Benchmark de conversão de tile | `color-engine` (`benches/`) | — |

## 3. Arquitetura

```
core-domain (tipos de tile)
      │
color-engine ── trait ColorTransformer ──► backend moxcms (Rust puro)
      │                                 └► backend lcms2 (desktop, opcional)
      ├── usado por brush-engine (cor do pincel no espaço de trabalho)
      ├── usado por raster-engine (conversão de tiles)
      └── usado por render-engine (DisplayTransform entra como uniform do shader)
```

Fluxos:
- **Importação:** decodificar a imagem, ler o perfil, converter para o espaço de trabalho, pré-multiplicar, cortar em tiles.
- **Exibição:** compor no espaço de trabalho; o shader aplica o `DisplayTransform`.
- **Exportação:** desmultiplicar, converter para o perfil de destino, embutir o perfil.

## 4. Modelo de dados

```rust
pub enum PixelFormat { Rgba8Premul, Rgba16Premul }
pub enum BlendSpace { Perceptual, Linear }

pub struct WorkingSpace { pub profile: IccProfile, pub kind: WorkingSpaceKind }

pub trait ColorTransformer {
    fn convert(&self, src: &IccProfile, dst: &IccProfile, px: &mut [u16], intent: Intent) -> Result<(), RabiscoError>;
}
```

`IccProfile` guarda os bytes do perfil e um hash (BLAKE3) para deduplicação em `assets` (SPEC-002).

## 5. Contratos afetados

| Contrato | Arquivo em `contracts/` | Mudança |
|----------|------------------------|---------|
| Metadados do documento | `contracts/document-format/scene.json` | Nenhuma: `color_profile`, `bit_depth` e `blend_space` já existem (SPEC-001 FR-004). Trocar o alfa pré-multiplicado por alfa direto (Q-001, opção a) exigiria Change Request. |
| DDL do formato | `contracts/document-format/rbsc-schema-v1.sql` | Nenhuma no cenário recomendado. |

## 6. Crates e módulos impactados

| Crate | Módulo | Tipo de mudança |
|-------|--------|----------------|
| `color-engine` | `space`, `pixel`, `blend_space`, `convert`, `display`, `backend` | Novo |
| `core-domain` | Tipos de pixel e de tile | Alterado (apenas se o `PixelFormat` precisar ser compartilhado) |

## 7. Compatibilidade e migração

- Versão anterior do schema: não existe (nada implementado).
- Estratégia de migração: o perfil e a profundidade são campos do documento; mudar a profundidade de um documento existente é a conversão FR-009, não uma migração de schema.

## 8. Decisões técnicas

### TD-001 — Perfil por hash
O perfil é guardado por hash em `assets` e referenciado pelo documento.

### TD-002 — Pré-multiplicação
Arredondamento para o inteiro mais próximo na pré-multiplicação e na divisão inversa; a perda é medida e documentada.

### TD-003 — Curvas de mesclagem linear
Curvas sRGB para linear em tabelas de 4096 entradas (16 bits) e em ponto flutuante na GPU.

### TD-004 — Conversões em 16 bits
Conversões em 16 bits internamente, mesmo para tiles de 8 bits, para manter o erro abaixo do piso de quantização.

### TD-005 — Transformação de exibição
Matriz 3×3 mais curvas, suficiente para perfis de matriz e curva (os de monitor comuns). Perfis de LUT ficam para depois do R1.

### TD-006 — Backend padrão
`moxcms` até decisão contrária da ADR-013; `lcms2` atrás de feature opcional.

## 9. Riscos de design

| Risco | Mitigação |
|-------|-----------|
| Interface do trait não cobre uma biblioteca futura | Testes de conformância compartilhados por backend |
| Perfis de monitor com LUT | Fora do R1; cair para sRGB com aviso |
