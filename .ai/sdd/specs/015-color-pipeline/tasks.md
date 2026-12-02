# SPEC-015: Pipeline de cor e perfis — Tasks

**Status:** tasks:draft (rascunho antecipado; não vinculante até design:approved)
**Requisitos:** `requirements.md`
**Design:** `design.md`

---

## 1. Verificação de prontidão

- [ ] `requirements:approved` em main.
- [ ] `design:approved` em main.
- [ ] Q-001 respondida pelo arquiteto de core e refletida na ADR-013.
- [ ] Spike (d) revisado por pessoa diferente do autor.
- [ ] Contratos afetados revisados pelos donos.

## Cobertura FR/NFR → Tarefas

| FR/NFR | Tarefa(s) |
|--------|-----------|
| FR-001 | T-001 |
| FR-002 | T-002 |
| FR-003 | T-003 |
| FR-004 | T-004 |
| FR-005 | T-005 |
| FR-006 | T-006 |
| FR-007 | T-007 |
| FR-008 | T-008 |
| FR-009 | T-002 |
| NFR-001 | T-009 |
| NFR-002 | T-009 |

## 3. Tarefas

### T-001 — Espaço de trabalho e perfil ICC
**Requisito:** FR-001
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** SPEC-001 T-004
**Checklist:**
- [ ] Criar o crate `color-engine` em `core/color-engine/`, conforme `docs/architecture/crates.toml`
- [ ] Implementar `IccProfile` (bytes, hash BLAKE3) e `WorkingSpace` (sRGB e Display P3)
- [ ] Embutir os perfis sRGB e Display P3 de referência (licença verificada)
- [ ] sRGB como padrão quando o documento não declara perfil
**AC:** O perfil sobrevive à ida e volta por `DocumentMeta`; documento sem perfil usa sRGB.
**Arquivos:** `core/color-engine/src/lib.rs`, `core/color-engine/src/space.rs`
**Verificação:** `cargo test -p color-engine`

### T-002 — Formato de pixel e conversão de profundidade
**Requisito:** FR-002, FR-009
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Implementar `PixelFormat` e a pré-multiplicação e o inverso com arredondamento ao inteiro mais próximo
- [ ] Implementar `convert_depth` entre 8 e 16 bits com relatório de perda
- [ ] Testes de propriedade: 16 bits ida e volta exato para alfa maior que zero; erro máximo documentado em 8 bits
**AC:** A perda medida em 8 bits pré-multiplicado fica registrada no teste e coincide com o relatório do spike (d).
**Arquivos:** `core/color-engine/src/pixel.rs`
**Verificação:** `cargo test -p color-engine`

### T-003 — Espaço de mesclagem
**Requisito:** FR-003
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-002
**Checklist:**
- [ ] Implementar `BlendSpace` e as tabelas sRGB para linear (4096 entradas)
- [ ] Função de composição de referência em CPU, usada pelos golden images (SPEC-004)
- [ ] Teste: composição perceptual e linear de dois pixels conhecidos
**AC:** A composição de referência reproduz os valores esperados em perceptual e em linear.
**Arquivos:** `core/color-engine/src/blend_space.rs`
**Verificação:** `cargo test -p color-engine`

### T-004 — Importação com conversão de perfil
**Requisito:** FR-004
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001, T-002, T-007
**Checklist:**
- [ ] Implementar `import_convert` e `ImportColorReport`
- [ ] Imagem sem perfil: assumir sRGB e registrar a suposição
- [ ] Imagem com perfil P3 em documento sRGB: converter e contar os pixels recortados
**AC:** O relatório lista perfil de origem, suposições e pixels recortados.
**Arquivos:** `core/color-engine/src/convert.rs`
**Verificação:** `cargo test -p color-engine`

### T-005 — Exportação com conversão e ICC embutido
**Requisito:** FR-005
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-004
**Checklist:**
- [ ] Implementar `export_convert` com recorte determinístico do gamut
- [ ] Teste de ΔE2000 contra a referência em ponto flutuante (grade de cores de P3 para sRGB)
- [ ] Devolver o perfil ICC de destino para o exportador embutir (SPEC-013)
**AC:** ΔE2000 máximo ≤ 1 para cores dentro do gamut, em 16 bits.
**Arquivos:** `core/color-engine/src/convert.rs`
**Verificação:** `cargo test -p color-engine`

### T-006 — Transformação de exibição
**Requisito:** FR-006
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-001
**Checklist:**
- [ ] Implementar `DisplayTransform` (matriz 3×3 e curvas) a partir de um perfil de monitor de matriz e curva
- [ ] Perfil ausente ou com LUT: cair para sRGB e devolver um aviso
- [ ] Documentar o formato dos uniforms que o `render-engine` consome (SPEC-004)
**AC:** A transformação sRGB para sRGB é identidade; P3 para sRGB coincide com a referência.
**Arquivos:** `core/color-engine/src/display.rs`
**Verificação:** `cargo test -p color-engine`

### T-007 — Trait ColorTransformer e backends
**Requisito:** FR-007
**Prioridade:** Must | **Estimativa:** 4h
**Dependências:** T-001
**Checklist:**
- [ ] Definir o trait `ColorTransformer`
- [ ] Backend `moxcms` (padrão) e backend `lcms2` atrás de feature opcional
- [ ] Suíte de testes de conformância compartilhada pelos dois backends
- [ ] Registrar as licenças das dependências na lista de licenças verificadas
- [ ] Build para `wasm32-unknown-unknown`, iOS e Android no CI (cross-compile)
**AC:** A suíte de conformância passa nos dois backends; o build cruzado do padrão fica verde.
**Arquivos:** `core/color-engine/src/backend.rs`
**Verificação:** `cargo test -p color-engine`

### T-008 — Atribuir e converter perfil do documento
**Requisito:** FR-008
**Prioridade:** Should | **Estimativa:** 4h
**Dependências:** T-005, SPEC-003 T-001
**Checklist:**
- [ ] Implementar `assign_profile` (metadados) e `convert_profile` (tiles)
- [ ] Expor as duas como operações do histórico (SPEC-003), com inversa
- [ ] Teste: converter e desfazer devolve os tiles originais (hash igual)
**AC:** Undo de `convert_profile` restaura os tiles originais.
**Arquivos:** `core/color-engine/src/convert.rs`
**Verificação:** `cargo test -p color-engine`

### T-009 — Benchmark de conversão e tolerância entre GPUs
**Requisito:** NFR-001, NFR-002
**Prioridade:** Must | **Estimativa:** 3h
**Dependências:** T-005, T-006
**Checklist:**
- [ ] Benchmark (criterion) da conversão de tile 256×256 em 8 e 16 bits
- [ ] Assert: ≤ 2 ms por tile no desktop de referência (hipótese até a DEC-004)
- [ ] Documentar o teste de tolerância entre GPUs, executado pelos golden images da SPEC-004
**AC:** Benchmark executa e o resultado fica registrado; o teste entre GPUs está especificado.
**Arquivos:** `core/color-engine/benches/convert.rs`
**Verificação:** `cargo bench -p color-engine`

## 4. Ordem de execução

```
T-001 ──┬─ T-002 ── T-003
        ├─ T-006
        └─ T-007 ── (T-004 também depende de T-001 e T-002)
T-004 ── T-005 ──┬─ T-008
                 └─ T-009 (também depende de T-006)
```

## 5. Riscos de implementação

| Risco | Tarefa afetada | Mitigação |
|-------|---------------|-----------|
| `lcms2` não compila sem `clang` e SDKs | T-007 | Feature opcional; o backend padrão é Rust puro |
| Cauda de erro do `moxcms` em 8 bits | T-005 | Converter em 16 bits ou ponto flutuante (TD-004) |
| Benchmark instável no CI | T-009 | Margem de 2× e registro do hardware |
