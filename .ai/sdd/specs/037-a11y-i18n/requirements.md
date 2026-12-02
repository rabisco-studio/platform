# SPEC-037: Acessibilidade e internacionalização

**Status:** requirements:draft
**Área:** clients
**Release:** R4
**Rigor:** spec-first
**Tags:** 
**ADRs:** ADR-003, ADR-018
**Depende de:** SPEC-016 (interface); SPEC-028 (layout); SPEC-011 (texto vetorial)
**Requisitos globais:** RNF-06.4, RNF-08.1, RNF-08.2, RNF-08.3, RNF-08.4

---

## 1. Overview

Esta spec define a acessibilidade e a internacionalização da interface: suporte a leitores de tela, contraste, escala de texto, redução de movimento, tradução para vários idiomas, convenções regionais, unidades de medida configuráveis e suporte a sistemas de escrita e fontes internacionais. Aplica-se à interface; o canvas tem alternativas navegáveis (lista de camadas e propriedades).

## 2. Goals

- Tornar a interface utilizável com tecnologias assistivas.
- Oferecer a interface em vários idiomas e convenções regionais.
- Permitir unidades de medida e fontes internacionais.

## 3. Non-Goals

- Sem tornar a pintura em si acessível a leitores de tela: o canvas é gráfico; oferecemos alternativas para a estrutura do documento.
- Sem tradução automática do conteúdo do usuário.
- Sem localização de tutoriais além dos idiomas escolhidos.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Todas as plataformas com interface | Leitor de tela da plataforma, tema de alto contraste, escala de texto | Dispositivos de referência (DEC-004, aberta) |

## 5. User Stories

### US-001 — Usar com leitor de tela
**Como** usuária cega, **quero** navegar pelas camadas e propriedades com o leitor de tela, **para** organizar o documento.
- **AC-001 [BEH]:** Controles e itens de camada têm rótulos e papéis semânticos anunciados pelo leitor de tela.

### US-002 — Usar no meu idioma
**Como** estudante, **quero** a interface no meu idioma e nas minhas unidades, **para** entender tudo.
- **AC-002 [BEH]:** Trocar o idioma muda todos os textos da interface sem reiniciar.

## 6. Requisitos Funcionais

### FR-001 (Should) [BEH]
**Cobre:** RNF-06.4
O SISTEMA DEVERIA expor rótulos, papéis e estados semânticos de todos os controles e itens de camada a leitores de tela, e oferecer uma lista navegável das camadas e propriedades como alternativa ao canvas.

### FR-002 (Should) [BEH]
**Cobre:** RNF-06.4
O SISTEMA DEVERIA oferecer tema de alto contraste, escala de texto ajustável, redução de movimento e indicadores que não dependam apenas da cor.

### FR-003 (Should) [BEH]
**Cobre:** RNF-08.1
O SISTEMA DEVERIA externalizar todos os textos da interface e oferecê-los em vários idiomas, trocáveis sem reiniciar.

### FR-004 (Could) [BEH]
**Cobre:** RNF-08.2
O SISTEMA PODE aplicar convenções regionais de data, hora, número e moeda.

### FR-005 (Could) [BEH]
**Cobre:** RNF-08.3
O SISTEMA PODE permitir configurar as unidades de medida (px, mm, cm, in, pt) com conversão pela resolução (DPI) do documento.

### FR-006 (Could) [BEH]
**Cobre:** RNF-08.4
O SISTEMA PODE suportar escritas da direita para a esquerda e fontes internacionais na interface e na entrada de texto.

## 7. Requisitos Não Funcionais

### NFR-001 [BEH]
**Cobre:** RNF-06.4
Os fluxos principais (criar documento, camadas, ferramentas, exportar) DEVEM ser completáveis com leitor de tela (verificado por roteiro de teste manual e automatizado).

### NFR-002 [BEH]
**Cobre:** RNF-08.1
Nenhum texto da interface DEVE estar fixo no código (verificado por lint de cadeias).

## 8. Restrições

- Sem lógica de domínio na interface.
- Texto do usuário no canvas segue a SPEC-011 e a SPEC-035; a interface não o traduz.
- Dados de idioma e de região são preferências do usuário (SPEC-018).

## 9. Decisões de Produto

- **D-001:** O canvas tem alternativa estrutural: lista de camadas e propriedades.
- **D-002:** Os idiomas de lançamento do R4 estão em pergunta aberta (Q-001).

## 10. Implementation FAQ

- **Q-001 (aberta):** Quais idiomas no lançamento do R4? O padrão recomendado é português (Brasil), inglês e espanhol, com a infraestrutura pronta para novos idiomas. **Impacto:** custo de tradução e de revisão. **Quem responde:** PO.
- **Q-002:** O texto da arte é traduzido? **R:** Não; é conteúdo do usuário.

## 11. Métricas de Sucesso

- Fluxos principais completáveis com leitor de tela.
- 0 cadeias fixas no código.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Traduções desatualizadas | Alta | Baixo | Fluxo de tradução com revisão |
| Escritas complexas na entrada de texto | Média | Médio | Testes com escritas representativas |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Leitor de tela na camada | Foco na camada "Fundo" | Anuncia nome, tipo, visibilidade e bloqueio |
| Unidade em mm | Documento de 300 DPI, 25,4 mm | Converte para 300 px |
