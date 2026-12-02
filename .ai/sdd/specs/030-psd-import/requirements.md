# SPEC-030: Importação de PSD (ADR-016)

**Status:** requirements:draft
**Área:** core
**Release:** R5
**Rigor:** anchored
**Tags:** format, security
**ADRs:** ADR-016, ADR-013
**Depende de:** SPEC-013 (relatório de importação e matriz de fidelidade); SPEC-015 (perfis de cor); SPEC-012 (grupos e ordem); SPEC-008 (máscaras); SPEC-004 (modos de mesclagem)
**Requisitos globais:** RF-07.4

---

## 1. Overview

Esta spec define a importação de arquivos PSD (somente leitura): camadas, grupos, opacidade, modos de mesclagem, máscaras básicas e perfil de cor, com relatório de fidelidade que lista o que foi preservado, aproximado ou descartado. A exportação para PSD não é prometida (ADR-016, product.md). O arquivo PSD é tratado como entrada não confiável.

## 2. Goals

- Abrir PSDs de trabalho preservando camadas, grupos, máscaras e modos de mesclagem suportados.
- Informar com clareza o que não foi preservado.
- Ler arquivos não confiáveis com segurança.

## 3. Non-Goals

- Sem exportação para PSD.
- Sem edição de camadas de texto, objetos inteligentes ou efeitos de camada do Photoshop: viram aproximações ou são descartados com aviso.
- Sem PSB (arquivo grande) no R5, salvo decisão posterior.
- Sem CMYK sem a SPEC-031: arquivos CMYK vão ao relatório.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop (Windows, macOS; Linux melhor esforço) | Recurso do editor desktop | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Abrir meu PSD
**Como** ilustradora, **quero** abrir um PSD que recebi, **para** continuar o trabalho no Rabisco.
- **AC-001 [BEH]:** As camadas, os grupos e as máscaras suportadas aparecem na ordem correta.
- **AC-002 [BEH]:** O relatório lista tudo que foi aproximado ou descartado.

## 6. Requisitos Funcionais

### FR-001 (Should) [BEH]
**Cobre:** RF-07.4
O SISTEMA DEVERIA importar PSD em RGB de 8 e 16 bits, criando a árvore de grupos e camadas raster com nome, visibilidade, opacidade, posição e ordem.

### FR-002 (Should) [BEH]
**Cobre:** RF-07.4
O SISTEMA DEVERIA mapear os modos de mesclagem do PSD para o conjunto do R1 e, quando não houver equivalente, usar o modo Normal e registrar a aproximação.

### FR-003 (Should) [BEH]
**Cobre:** RF-07.4
O SISTEMA DEVERIA importar máscaras de camada e de grupo básicas e o perfil ICC embutido, convertendo as cores para o espaço de trabalho (SPEC-015).

### FR-004 (Should) [BEH]
**Cobre:** RF-07.4
O SISTEMA DEVERIA tratar camadas de texto, objetos inteligentes e camadas de ajuste usando a visualização rasterizada embutida quando existir, e registrar a aproximação ou o descarte no relatório.

### FR-005 (Should) [BEH]
**Cobre:** RF-07.4
O SISTEMA DEVERIA gerar um relatório de fidelidade por importação (preservado, aproximado, descartado) e nunca falhar em silêncio.

### FR-006 (Should) [BEH]
**Cobre:** RF-07.4
O SISTEMA DEVERIA ler PSD de forma segura: limites de tamanho, de memória e de profundidade, rejeição de arquivos malformados com erro legível e testes de fuzzing.

## 7. Requisitos Não Funcionais

### NFR-001 [SEC]
**Cobre:** RF-07.4
O leitor NÃO DEVE travar, estourar memória ou executar código com arquivos malformados (verificado por fuzzing contínuo e corpus de arquivos corrompidos).

### NFR-002 [PERF]
**Cobre:** RF-07.4
A importação de um PSD de 4096×4096 com 30 camadas DEVE completar em ≤ 10 s (hipótese).

## 8. Restrições

- O formato PSD é documentado publicamente, mas o código não pode ser copiado de implementações GPL (tech-stack, regra 1); a biblioteca ou implementação própria passa por verificação de licença.
- A cobertura completa do PSD é um projeto à parte (ADR-016): o escopo é a matriz de fidelidade.
- Entrada não confiável: leitura em segundo plano, com limites.

## 9. Decisões de Produto

- **D-001:** PSD é somente importação.
- **D-002:** O que não for preservado vai ao relatório.
- **D-003:** Camadas de texto, objetos inteligentes e efeitos viram raster ou são descartados.

## 10. Implementation FAQ

- **Q-001:** O que acontece com PSD em CMYK? **R:** Entra no relatório como não suportado até a SPEC-031 oferecer a conversão.
- **Q-002:** Camadas de texto continuam editáveis? **R:** Não; viram raster (aproximação) com aviso.

## 11. Métricas de Sucesso

- 100% das importações geram relatório.
- 0 falhas do leitor no fuzzing.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Fidelidade divergente do Photoshop | Alta | Médio | Matriz de fidelidade e relatório |
| Arquivos malformados | Média | Alto | Limites e fuzzing |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Modo de mesclagem sem equivalente | Linear Burn | Normal; relatório: aproximado |
| Camada de ajuste | Curves | Descartada; relatório a lista |
