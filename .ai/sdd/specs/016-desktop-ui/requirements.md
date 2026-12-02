# SPEC-016: Interface desktop (Flutter): painéis, atalhos, temas, tutoriais, biblioteca local

**Status:** requirements:draft
**Área:** clients
**Release:** R1
**Rigor:** spec-first
**Tags:** 
**ADRs:** ADR-003, ADR-008
**Depende de:** Spike (b) (Flutter, wgpu e caneta; ADR-003); SPEC-002 (abrir, salvar e recuperar); SPEC-004 (canvas); SPEC-005 (pincéis); SPEC-012 (camadas e pranchetas); SPEC-013 (importar e exportar); SPEC-015 (cor)
**Requisitos globais:** RF-02.5, RF-10.1, RF-10.3, RF-10.6, RF-10.7, RNF-03.1, RNF-03.5, RNF-06.1, RNF-06.2, RNF-06.3, RNF-06.5

---

## 1. Overview

Esta spec define a interface desktop em Flutter: a janela do editor, os painéis (camadas, ferramentas, propriedades, cor), a biblioteca local de documentos, os atalhos, os temas claro e escuro, a navegação por teclado e os tutoriais mínimos. A interface não contém lógica de domínio: tudo vem do core pela ponte (bridge). A escolha do Flutter é hipótese até a ADR-003 ser aprovada com o resultado do spike (b).

## 2. Goals

- Entregar um editor desktop completo para o R1 em Windows e macOS, com Linux em melhor esforço.
- Apresentar a biblioteca local: criar, abrir, duplicar, renomear e excluir documentos.
- Oferecer atalhos, temas e navegação por teclado.
- Ajudar iniciantes com tutoriais e dicas contextuais mínimos.

## 3. Non-Goals

- Sem tablets, smartphones e web: R4 (SPEC-026, SPEC-027, SPEC-028).
- Sem personalização de painéis e de atalhos: SPEC-036.
- Sem acessibilidade completa e internacionalização: SPEC-037 (R4).
- Sem lógica de domínio na interface (conventions: Flutter e React).

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Windows | Tier 1 | Desktop e notebook de referência (DEC-004, aberta) |
| macOS | Tier 1 | Notebook de referência (DEC-004, aberta) |
| Linux | Melhor esforço (DEC-011, aberta) | Sem dispositivo de referência |

## 5. User Stories

### US-001 — Gerenciar documentos
**Como** ilustradora, **quero** ver, abrir, duplicar, renomear e excluir meus documentos locais, **para** organizar meu trabalho.
- **AC-001 [BEH]:** A biblioteca lista os documentos locais com miniatura e data; as ações funcionam e exigem confirmação para excluir.
- **AC-002 [BEH]:** Ao abrir um documento com recuperação pendente, a interface oferece restaurar o estado.

### US-002 — Trabalhar com eficiência
**Como** artista, **quero** atalhos de teclado e navegação por teclado, **para** trabalhar rápido.
- **AC-003 [BEH]:** Os atalhos principais funcionam e todos os controles são alcançáveis por Tab.

### US-003 — Aprender
**Como** iniciante, **quero** dicas e um tutorial curto, **para** começar sem frustração.
- **AC-004 [BEH]:** Na primeira execução, um tutorial curto apresenta as ferramentas; dicas contextuais podem ser desativadas.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-10.1, RNF-03.5
O SISTEMA DEVE apresentar a janela do editor com a área de desenho, o painel de camadas, o painel de ferramentas, o painel de propriedades e o seletor de cor, e DEVE exibir o canvas renderizado pelo core.

### FR-002 (Must) [BEH]
**Cobre:** RF-10.1
O SISTEMA DEVE encaminhar os eventos de ponteiro (posição, pressão, inclinação e carimbo de tempo) ao `input-engine` e NÃO DEVE conter lógica de domínio.

### FR-003 (Must) [BEH]
**Cobre:** RF-02.5
O SISTEMA DEVE oferecer uma biblioteca local com criar, abrir, duplicar, renomear e excluir documentos, miniaturas e abertura recente, e oferecer a recuperação quando houver estado pendente (SPEC-002).

### FR-004 (Must) [BEH]
**Cobre:** RF-10.3
O SISTEMA DEVE fornecer atalhos de teclado padrão para as ações principais (ferramentas, desfazer, refazer, zoom, salvar, exportar) e exibi-los na interface.

### FR-005 (Must) [BEH]
**Cobre:** RNF-06.3
O SISTEMA DEVE permitir operar todos os controles da interface por teclado, com ordem de foco previsível e foco visível.

### FR-006 (Should) [BEH]
**Cobre:** RF-10.6, RNF-06.2
O SISTEMA DEVERIA oferecer temas claro e escuro, seguindo o tema do sistema por padrão.

### FR-007 (Must) [BEH]
**Cobre:** RNF-06.1, RNF-03.5
O SISTEMA DEVE adaptar o layout a diferentes tamanhos de janela, recolhendo ou reposicionando painéis sem perder o acesso às funções.

### FR-008 (Should) [BEH]
**Cobre:** RF-10.7, RNF-06.5
O SISTEMA DEVERIA oferecer um tutorial curto na primeira execução, dicas contextuais desativáveis e acesso à ajuda.

### FR-009 (Must) [BEH]
**Cobre:** RNF-03.1
O SISTEMA DEVE ser empacotado para Windows e macOS (Tier 1), com Linux em melhor esforço, com build verde no CI.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-03.5
A interface NÃO DEVE adicionar mais de 8 ms (p95) à latência do pipeline de pintura com caneta (meta do spike (b)).

### NFR-002 [BEH]
**Cobre:** RNF-06.3
Todos os controles interativos DEVEM ser alcançáveis por teclado (verificado por teste de interface).

## 8. Restrições

- A interface não contém lógica de domínio: tudo vem do core pela ponte (conventions.md).
- Clientes gerados a partir de contratos nunca são editados à mão.
- A decisão por Flutter é hipótese até a ADR-003 aprovada com o spike (b).
- A interface respeita offline-first: abrir e editar não dependem de rede (P-02, ADR-008).

## 9. Decisões de Produto

- **D-001:** O R1 entrega interface desktop; adaptações para tablet e web são do R4.
- **D-002:** Os atalhos padrão seguem as convenções de cada plataforma (Ctrl no Windows e Linux, Cmd no macOS).
- **D-003:** Tutoriais mínimos no R1; conteúdo ampliado depois.

## 10. Implementation FAQ

- **Q-001:** E se o spike (b) reprovar o Flutter? **R:** A ADR-003 indica o plano B; esta spec seria reescrita para o novo toolkit mantendo os requisitos.
- **Q-002:** Onde ficam as preferências do usuário? **R:** Em armazenamento local do cliente; no R2 entram as preferências sincronizadas (SPEC-018).

## 11. Métricas de Sucesso

- Latência adicional da interface ≤ 8 ms p95 no benchmark do spike (b).
- 100% dos controles alcançáveis por teclado.
- Builds verdes em Windows e macOS.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Flutter adiciona latência perceptível à caneta | Média | Alto | Spike (b) e plano B da ADR-003 |
| Textura do canvas lenta entre core e Flutter | Média | Alto | Medir no spike (b); compartilhar textura da GPU |
| Diferenças entre Windows, macOS e Linux | Alta | Médio | CI por plataforma; Linux em melhor esforço |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Excluir documento | Escolher excluir | Confirmação; depois remoção da biblioteca |
| Janela estreita | Largura reduzida | Painéis recolhidos em abas |
| Tema do sistema escuro | Primeira execução | Tema escuro aplicado |
