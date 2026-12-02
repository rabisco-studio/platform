# SPEC-035: Tipografia avançada

**Status:** requirements:draft
**Área:** core
**Release:** R5
**Rigor:** spec-first
**Tags:** 
**ADRs:** ADR-006, ADR-016
**Depende de:** SPEC-011 (texto vetorial editável); SPEC-009 (caminhos); SPEC-010 (formas)
**Requisitos globais:** RF-04.8

---

## 1. Overview

Esta spec amplia o texto vetorial do R1 (SPEC-011) com tipografia avançada: recursos OpenType (ligaduras, kerning, conjuntos estilísticos), fontes variáveis, texto em caminho, texto dentro de formas, estilos de parágrafo e de caractere, tabulações, recuos e hifenização, e um painel de glifos.

## 2. Goals

- Dar controle tipográfico profissional ao texto vetorial.
- Reutilizar as formas e os caminhos como contêineres de texto.
- Manter o texto editável e portátil.

## 3. Non-Goals

- Sem edição de fontes.
- Sem texto vertical completo (apenas o básico, a definir).
- Sem tradução ou correção ortográfica.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Recurso do editor desktop | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Controlar a tipografia
**Como** designer, **quero** ligaduras, kerning e fontes variáveis, **para** compor texto com qualidade profissional.
- **AC-001 [BEH]:** Ativar um recurso OpenType muda o layout do texto como esperado e persiste no documento.

### US-002 — Texto em curva
**Como** designer, **quero** que o texto siga um caminho, **para** criar logotipos e selos.
- **AC-002 [VIS]:** O texto segue a curva e permanece editável (golden image).

## 6. Requisitos Funcionais

### FR-001 (Could) [BEH]
**Cobre:** RF-04.8
O SISTEMA PODE suportar recursos OpenType (ligaduras, kerning, conjuntos estilísticos, numerais) ativáveis por trecho.

### FR-002 (Could) [BEH]
**Cobre:** RF-04.8
O SISTEMA PODE suportar fontes variáveis, com eixos (peso, largura, inclinação) ajustáveis por trecho.

### FR-003 (Could) [BEH]
**Cobre:** RF-04.8
O SISTEMA PODE dispor texto ao longo de um caminho e dentro de uma forma, mantendo-o editável.

### FR-004 (Could) [BEH]
**Cobre:** RF-04.8
O SISTEMA PODE oferecer estilos de parágrafo e de caractere reutilizáveis, tabulações, recuos e hifenização.

### FR-005 (Could) [BEH]
**Cobre:** RF-04.8
O SISTEMA PODE oferecer um painel de glifos para inserir caracteres alternativos e especiais.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-04.8
O layout de um bloco de 1.000 caracteres com recursos OpenType ativos DEVE manter a digitação dentro do frame time alvo (p95 ≤ 16,6 ms).

## 8. Restrições

- Novos atributos de texto exigem Change Request no contrato da cena (decisão da SPEC-011 Q-001).
- Fontes embutidas respeitam a licença (SPEC-011).
- Sem dependências de licença incompatível (tech-stack, regra 1).

## 9. Decisões de Produto

- **D-001:** Estilos de texto são dados do documento, não preferências do usuário.
- **D-002:** O texto em caminho permanece editável.

## 10. Implementation FAQ

- **Q-001:** Os recursos OpenType persistem no arquivo? **R:** Sim, como atributos do trecho, dependentes do contrato aprovado na SPEC-011.

## 11. Métricas de Sucesso

- Layout idêntico ao reabrir com a mesma fonte.
- Golden images de texto em caminho dentro de 2/255.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Diferenças de layout entre plataformas | Média | Médio | Layout no core e testes golden |
| Atributos fora do contrato | Média | Médio | Change Request |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Ligadura fi | Ativar `liga` | Glifo de ligadura no lugar de f e i |
| Texto em círculo | Caminho circular | Texto acompanha a curva |
