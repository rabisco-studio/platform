# SPEC-008: Máscaras raster, transparência e máscaras de grupo

**Status:** requirements:draft
**Área:** core
**Release:** R1
**Rigor:** spec-first
**Tags:** perf
**ADRs:** ADR-006, ADR-013
**Depende de:** SPEC-001 (`MaskData` e nós); SPEC-004 (aplicação de máscaras no render); SPEC-005 (pintura na máscara); SPEC-007 (máscara a partir da seleção); SPEC-006 (tiles de máscara)
**Requisitos globais:** RF-03.8, RF-03.10, RF-05.5

---

## 1. Overview

Esta spec define as máscaras raster, o tratamento de transparência e canais alfa e as máscaras de grupo. Uma máscara oculta partes de um nó sem apagar o conteúdo. A SPEC-001 já declara `MaskData` e a SPEC-004 aplica a máscara na composição; aqui ficam a edição, os estados e as operações sobre máscaras e o controle do alfa.

## 2. Goals

- Criar, pintar e gerenciar máscaras raster em qualquer camada ou grupo.
- Controlar o alfa: travar transparência e visualizar o fundo xadrez.
- Aplicar máscara a um grupo inteiro.
- Mascarar de forma não destrutiva e reversível.

## 3. Non-Goals

- Sem máscaras de recorte vetorial: SPEC-009 e SPEC-010.
- Sem refinamento automático de bordas por IA.
- Sem renderização da máscara em si: SPEC-004.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Desktop | Edição de máscara com os mesmos pincéis | Desktop e notebook de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Mascarar sem apagar
**Como** ilustradora, **quero** esconder partes de uma camada com uma máscara, **para** poder voltar atrás.
- **AC-001 [BEH]:** Pintar de preto na máscara esconde a região e pintar de branco a revela, sem alterar os tiles da camada.

### US-002 — Controlar a transparência
**Como** artista, **quero** travar a transparência de uma camada, **para** pintar só onde já há conteúdo.
- **AC-002 [BEH]:** Com o alfa travado, um traço não altera o alfa de nenhum pixel.

### US-003 — Mascarar um grupo
**Como** designer, **quero** aplicar uma máscara a um grupo, **para** recortar todos os filhos de uma vez.
- **AC-003 [VIS]:** Um grupo com máscara recorta os filhos compostos (golden image).

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-03.8
O SISTEMA DEVE permitir criar uma máscara raster para qualquer nó não-Document, inicialmente toda revelada ou toda oculta, e editá-la com os pincéis.

### FR-002 (Must) [BEH]
**Cobre:** RF-03.8
O SISTEMA DEVE permitir desativar, inverter, excluir e aplicar (mesclar ao conteúdo) uma máscara, todas como operações desfazíveis.

### FR-003 (Must) [BEH]
**Cobre:** RF-03.10
O SISTEMA DEVE preservar o canal alfa de todas as camadas raster e exibir a transparência sobre um fundo xadrez configurável.

### FR-004 (Must) [BEH]
**Cobre:** RF-03.10
O SISTEMA DEVE oferecer o travamento de transparência por camada, de modo que edições não alterem o alfa dos pixels.

### FR-005 (Should) [BEH]
**Cobre:** RF-05.5
O SISTEMA DEVERIA permitir máscara em Group, recortando todos os filhos compostos.

### FR-006 (Should) [BEH]
**Cobre:** RF-03.8
O SISTEMA DEVERIA criar uma máscara a partir da seleção atual (SPEC-007) e uma seleção a partir de uma máscara.

### FR-007 (Could) [BEH]
**Cobre:** RF-03.8
O SISTEMA PODE permitir vincular ou desvincular a transformação da máscara à da camada.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-03.8
Pintar na máscara DEVE ter a mesma latência da pintura em camada (entrada até a tela p95 ≤ 30 ms, RNF-01.3).

## 8. Restrições

- A máscara é um atributo do nó, não um nó da árvore (SPEC-001 FR-001).
- Todo conteúdo de máscara é tile e passa pelo commit atômico (P-02, P-04).
- Mudança no formato dos tiles de máscara exige Change Request (ver Q-001).

## 9. Decisões de Produto

- **D-001:** A máscara é não destrutiva: aplicar é uma operação explícita.
- **D-002:** Valores: 0 oculta e 1 revela; a máscara multiplica o alfa do nó.
- **D-003:** Máscaras de grupo ficam como Should porque dependem do isolamento de grupo da SPEC-004.

## 10. Implementation FAQ

- **Q-001 (aberta):** Qual é o formato dos tiles de uma máscara: RGBA como as camadas (reuso do contrato) ou um canal único (R8 ou R16)? O canal único usa um quarto da memória e do disco, mas exige uma variante no contrato de tile (`contracts/document-format/tile.json`, SPEC-001 e SPEC-002). **Recomendação:** canal único, via Change Request antes da aprovação do formato v1.0.0. **Impacto:** SPEC-001, SPEC-002, SPEC-006. **Quem responde:** arquiteto de core. Bloqueia `requirements:approved`.
- **Q-002:** O que acontece com uma máscara quando a camada é transformada? **R:** Se vinculada, a máscara acompanha a transformação; se não, fica no lugar (FR-007).

## 11. Métricas de Sucesso

- 0 alterações de alfa em camadas com transparência travada nos testes.
- Máscara aplicada e desfeita restaura os hashes dos tiles.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Custo de memória das máscaras em RGBA | Alta | Médio | Q-001: canal único |
| Composição mais lenta com muitas máscaras | Média | Médio | Cache de grupo (SPEC-004 FR-007) |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Revelar | Pintar branco na máscara | Região revelada; tiles da camada intactos |
| Alfa travado | Traço com `alpha_locked` | Cor muda; alfa não |
| Máscara de grupo | Máscara circular em grupo | Todos os filhos recortados pelo círculo |
