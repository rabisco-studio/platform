# SPEC-027: Cliente web (ADR-004)

**Status:** requirements:draft
**Área:** clients
**Release:** R4
**Rigor:** anchored
**Tags:** format, perf
**ADRs:** ADR-004, ADR-002, ADR-007, ADR-008
**Depende de:** Spike (e) (Flutter web ou React com WebAssembly; ADR-004); Spike (a) (WebGPU e WASM); Spike (c) (SQLite em OPFS sem WAL); SPEC-002 (formato); SPEC-004 (render); SPEC-013 (importação e exportação)
**Requisitos globais:** RNF-03.3

---

## 1. Overview

Esta spec define o cliente web: o editor rodando no navegador sobre o mesmo core Rust compilado para WebAssembly e renderizado com WebGPU. A persistência local usa SQLite em WASM sobre OPFS, que no navegador não tem modo WAL (spike (c)); por isso a web é um modo de armazenamento diferente, com diário de reversão. A escolha entre React e Flutter web é condicionada ao spike (e).

## 2. Goals

- Entregar o editor completo no navegador, sem instalação.
- Funcionar offline (PWA) com persistência local confiável.
- Detectar navegadores sem os recursos necessários e orientar o usuário.
- Respeitar orçamentos de tamanho e de carregamento.

## 3. Non-Goals

- Sem suporte a navegadores sem WebGPU além do fallback reduzido definido no design.
- Sem recursos exclusivos de desktop (acesso irrestrito ao sistema de arquivos).
- Sem escrita concorrente de várias abas no mesmo documento.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Navegadores desktop (Chrome, Edge, Firefox, Safari em versões atuais) | WebGPU e WASM; fallback reduzido a definir | Matriz de navegadores do spike (a) |
| Navegadores móveis (Tier 3) | Melhor esforço | A definir |

## 5. User Stories

### US-001 — Usar sem instalar
**Como** estudante, **quero** abrir o editor no navegador, **para** começar sem instalar nada.
- **AC-001 [BEH]:** O editor carrega, mostra um aviso claro se o navegador não é suportado e permite criar e salvar um documento local.

### US-002 — Não perder o trabalho no navegador
**Como** usuária, **quero** que meu trabalho sobreviva a fechar a aba, **para** continuar depois.
- **AC-002 [BEH]:** Fechar e reabrir o navegador restaura o documento, com integridade verificada.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVE executar o core Rust compilado para WebAssembly e renderizar com WebGPU, com fallback para um modo reduzido (sem shaders de compute) quando o navegador não oferecer WebGPU completo.

### FR-002 (Must) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVE persistir o documento localmente com SQLite em WASM sobre OPFS, em modo de diário de reversão (sem WAL), mantendo atomicidade e verificação de integridade.

### FR-003 (Must) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVE impedir a escrita concorrente de várias abas no mesmo documento, abrindo a segunda aba em modo somente leitura com aviso.

### FR-004 (Must) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVE detectar os recursos necessários (WebGPU, WASM, OPFS, isolamento de origem quando exigido) e exibir uma mensagem clara com o que falta.

### FR-005 (Should) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVERIA funcionar offline como aplicação web progressiva (service worker com cache dos recursos).

### FR-006 (Should) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVERIA importar e exportar arquivos pela API de acesso a arquivos do navegador, com alternativa por download e envio quando indisponível.

### FR-007 (Must) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVE solicitar armazenamento persistente, informar a cota disponível e avisar sobre o risco de remoção de dados do navegador quando o documento ainda não estiver na nuvem.

### FR-008 (Must) [BEH]
**Cobre:** RNF-03.3
O SISTEMA DEVE receber a entrada de caneta, mouse e toque por eventos de ponteiro, com pressão e inclinação quando o navegador as fornecer.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-03.3
O tamanho do pacote inicial (WASM mais JavaScript) e o tempo até a interação (TTI) DEVEM cumprir as metas definidas a partir do spike (e) (hipótese a validar: pacote compactado ≤ 8 MB, TTI ≤ 5 s em conexão de referência).

### NFR-002 [PERF]
**Cobre:** RNF-03.3
A latência adicional da interface web à caneta DEVE ficar dentro da meta do spike (e).

## 8. Restrições

- A web depende do resultado do spike (e) e do spike (a) (ADR-004).
- O SQLite no navegador não tem WAL (spike (c)); a atomicidade vem do diário de reversão.
- Sem lógica de domínio na interface (conventions.md).
- A opção `opfs-sahpool` do SQLite permite uma conexão exclusiva por perfil.

## 9. Decisões de Produto

- **D-001:** A web é um modo de armazenamento próprio (sem WAL), documentado na ADR-007 antes do R4.
- **D-002:** Abas concorrentes: a segunda é somente leitura.
- **D-003:** A web não é prioridade de lançamento (product.md, pergunta nº 2): entra no R4.

## 10. Implementation FAQ

- **Q-001 (aberta):** Qual UI web: React com WebAssembly ou Flutter web (ADR-004)? A decisão depende do resultado do spike (e), que depende do spike (a). **Recomendação:** esperar o spike; se o Flutter web atender aos critérios de tamanho, TTI e latência, adotar UI única; senão, React sobre WASM. **Impacto:** esta spec (FR de interface), SPEC-028 e a estratégia de clientes. **Quem responde:** arquiteto de clientes. Bloqueia `design:approved`. **Decisão do PO em 2026-12-02:** aguardar o resultado do spike (e); nada é construído antes.
- **Q-002:** O WAL pode ser usado no navegador? **R:** Não; o spike (c) mostrou que os VFS de OPFS recusam o WAL.

## 11. Métricas de Sucesso

- Pacote e TTI dentro das metas do spike (e).
- 0 corrupções de documento em testes de fechamento forçado do navegador.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| WebGPU ausente em navegadores relevantes | Média | Alto | Fallback reduzido e mensagem clara |
| Remoção de dados do navegador | Média | Alto | Armazenamento persistente e sincronização com a nuvem |
| Aba dupla corrompe o documento | Média | Alto | Bloqueio entre abas |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Navegador sem WebGPU | Abrir o editor | Modo reduzido com aviso |
| Segunda aba | Abrir o mesmo documento | Somente leitura com aviso |
| Fechar o navegador no meio de um traço | Reabrir | Documento íntegro; no máximo o traço em andamento é perdido |
