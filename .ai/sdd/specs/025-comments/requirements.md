# SPEC-025: Comentários e revisão

**Status:** requirements:draft
**Área:** backend
**Release:** R3
**Rigor:** spec-first
**Tags:** 
**ADRs:** ADR-005, ADR-018
**Depende de:** SPEC-023 (permissões: papel de comentarista); SPEC-021 (distribuição); SPEC-018 (identidade)
**Requisitos globais:** RF-09.5

---

## 1. Overview

Esta spec define comentários e revisão: comentários ancorados a um ponto, a um nó ou a uma região do documento, conversas em fios, resolução e menções. Os comentários são entidades do servidor, separadas da cena e do formato `.rbsc` v1; por isso não alteram o contrato de formato.

## 2. Goals

- Permitir revisar o trabalho com comentários ancorados.
- Organizar a conversa em fios que podem ser resolvidos.
- Notificar quem foi mencionado.

## 3. Non-Goals

- Sem comentários dentro do arquivo `.rbsc` no R3.
- Sem anotações desenhadas a mão no documento.
- Sem integração com ferramentas externas de revisão.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Backend (Java e Spring Boot, modular monolith) | Módulo do backend atrás de API HTTPS e WebSocket | Ambiente de homologação (a definir; DEC-005) |

## 5. User Stories

### US-001 — Comentar um detalhe
**Como** revisora, **quero** comentar um ponto do documento, **para** indicar o ajuste.
- **AC-001 [BEH]:** O comentário fica ancorado ao nó e à posição; se o nó for excluído, o comentário é mantido como órfão visível.

### US-002 — Resolver uma conversa
**Como** autora, **quero** marcar um fio como resolvido, **para** acompanhar o que falta.
- **AC-002 [BEH]:** Fios resolvidos podem ser reabertos.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-09.5
O SISTEMA DEVE permitir criar comentários ancorados a um ponto, a um nó ou a uma região, com autor, data e texto, por quem tem o papel de comentarista ou superior.

### FR-002 (Must) [BEH]
**Cobre:** RF-09.5
O SISTEMA DEVE organizar respostas em fios e permitir editar e excluir o próprio comentário, e resolver ou reabrir um fio.

### FR-003 (Should) [BEH]
**Cobre:** RF-09.5
O SISTEMA DEVERIA suportar menções (@) a membros do documento e notificar os mencionados.

### FR-004 (Should) [BEH]
**Cobre:** RF-09.5
O SISTEMA DEVERIA manter um comentário cujo nó foi excluído como órfão visível, sem perder o texto.

### FR-005 (Should) [BEH]
**Cobre:** RF-09.5
O SISTEMA DEVERIA entregar novos comentários aos participantes conectados em tempo quase real.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-09.5
A listagem de comentários de um documento com 500 comentários DEVE responder em p95 ≤ 300 ms.

## 8. Restrições

- Comentários não entram no `.rbsc` v1; mudar isso exige Change Request e promoção da spec para anchored.
- Permissões verificadas no servidor (P-10).
- Comentários são dados pessoais: retenção e exclusão conforme ADR-018.

## 9. Decisões de Produto

- **D-001:** Comentários são entidades do servidor, fora da cena.
- **D-002:** A âncora é o identificador do nó mais a posição relativa ao nó.
- **D-003:** Comentários de documento excluído seguem a retenção do documento.

## 10. Implementation FAQ

- **Q-001:** Comentários funcionam offline? **R:** Leitura do que foi baixado; novos comentários vão para uma fila local de envio e são enviados ao reconectar.
- **Q-002:** O que ocorre com a âncora se o nó se move? **R:** A âncora é relativa ao nó, então acompanha o movimento.

## 11. Métricas de Sucesso

- 100% dos comentários com âncora válida ou órfã marcada.
- p95 da listagem ≤ 300 ms.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Âncora perde sentido após grandes edições | Média | Baixo | Estado órfão e posição relativa ao nó |
| Notificações em excesso | Média | Baixo | Agrupamento e preferências |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Comentário em nó excluído | Nó removido depois | Comentário órfão visível |
| Menção | @ana em um fio | Ana é notificada se for membro |
