# SPEC-023: Compartilhamento e permissões

**Status:** requirements:draft
**Área:** backend
**Release:** R3
**Rigor:** anchored
**Tags:** security, privacy, contract
**ADRs:** ADR-009, ADR-018, ADR-005
**Depende de:** SPEC-018 (interface `Authorizer`); SPEC-019 (documentos); SPEC-020 (blobs); SPEC-021 (sincronização)
**Requisitos globais:** RF-08.9, RF-08.10, RF-09.6

---

## 1. Overview

Esta spec define o compartilhamento de documentos e o controle de acesso: papéis (proprietário, editor, comentarista e leitor), convites por e-mail, links de compartilhamento, gestão e revogação de permissões. A autoridade é do servidor (P-10): todos os módulos (documentos, blobs, sincronização, colaboração, comentários) consultam a mesma interface de autorização.

## 2. Goals

- Compartilhar documentos com pessoas específicas e definir o que cada uma pode fazer.
- Revogar acessos com efeito rápido e comprovado.
- Registrar quem tem acesso e quem concedeu.
- Aplicar as permissões de forma uniforme em todos os módulos.

## 3. Non-Goals

- Sem equipes e organizações com administração central no R3.
- Sem permissões por camada ou por região do documento.
- Sem edição simultânea em si: SPEC-024.
- Sem remover o conteúdo já sincronizado no dispositivo de quem perdeu o acesso (ver FAQ).

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Backend (Java e Spring Boot, modular monolith) | Módulo do backend atrás de API HTTPS e WebSocket | Ambiente de homologação (a definir; DEC-005) |

## 5. User Stories

### US-001 — Compartilhar com uma pessoa
**Como** ilustradora, **quero** convidar uma pessoa por e-mail com um papel definido, **para** colaborar.
- **AC-001 [BEH]:** O convite chega ao e-mail; ao aceitar, a pessoa acessa o documento com o papel concedido.

### US-002 — Retirar um acesso
**Como** proprietária, **quero** remover o acesso de alguém, **para** proteger meu trabalho.
- **AC-002 [BEH]:** Depois da revogação, o servidor rejeita operações e downloads do ex-colaborador em até 60 s.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-08.10
O SISTEMA DEVE definir os papéis proprietário, editor, comentarista e leitor, com as permissões de cada um (ler, comentar, editar, compartilhar, excluir), por documento.

### FR-002 (Must) [BEH]
**Cobre:** RF-08.9, RF-09.6
O SISTEMA DEVE permitir convidar pessoas por e-mail, inclusive quem ainda não tem conta, com papel definido, token de uso único e expiração.

### FR-003 (Must) [BEH]
**Cobre:** RF-09.6
O SISTEMA DEVE permitir aceitar e recusar convites, e DEVE vincular o convite ao e-mail verificado do convidado.

### FR-004 (Must) [BEH]
**Cobre:** RF-08.10
O SISTEMA DEVE permitir listar, alterar e remover as permissões de um documento, restritas a quem tem a permissão de compartilhar.

### FR-005 (Must) [BEH]
**Cobre:** RF-08.10
O SISTEMA DEVE aplicar as permissões no servidor em todos os módulos que acessam o documento (documentos, blobs, sincronização, colaboração e comentários), por uma interface única de autorização.

### FR-006 (Must) [BEH]
**Cobre:** RF-08.10
O SISTEMA DEVE tornar a revogação efetiva em até 60 segundos, incluindo sessões de sincronização e de colaboração em andamento; URLs pré-assinadas já emitidas expiram pela validade curta.

### FR-007 (Should) [BEH]
**Cobre:** RF-08.9
O SISTEMA DEVERIA permitir compartilhar por link somente leitura, com token não adivinhável, expiração opcional e revogação.

### FR-008 (Must) [BEH]
**Cobre:** RF-08.10
O SISTEMA DEVE registrar na auditoria todo convite, aceite, alteração e revogação de permissão, e DEVE exibir ao proprietário quem tem acesso e quem o concedeu.

### FR-009 (Could) [BEH]
**Cobre:** RF-08.10
O SISTEMA PODE permitir transferir a propriedade do documento a outro usuário.

## 7. Requisitos Não Funcionais

### NFR-001 [BEH]
**Cobre:** RF-08.10
A revogação DEVE ser efetiva em ≤ 60 s (verificado por teste de integração).

### NFR-002 [PERF]
**Cobre:** RF-08.10
A decisão de autorização DEVE custar p95 ≤ 20 ms.

## 8. Restrições

- A autoridade das permissões é do servidor (P-10).
- Dados de convidados e de membros são dados pessoais: minimização e retenção conforme ADR-018.
- O servidor não interpreta a cena (P-05): permissões são por documento, não por nó.

## 9. Decisões de Produto

- **D-001:** Quatro papéis no R3.
- **D-002:** Link de compartilhamento só de leitura.
- **D-003:** Revogação efetiva em até 60 s.

## 10. Implementation FAQ

- **Q-001:** O que acontece com a cópia local de quem perdeu o acesso? **R:** O servidor rejeita novas operações e downloads, mas não pode apagar o que já está no dispositivo da pessoa; isso é uma limitação honesta a constar nos termos e na interface.
- **Q-002:** Há limite de colaboradores? **R:** A quantidade de editores simultâneos é limitada pela SPEC-024; o número de membros é definido na etapa de design.

## 11. Métricas de Sucesso

- 100% das decisões de acesso passam pelo `Authorizer`.
- 0 acessos após a revogação nos testes de integração.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Revogação lenta por cache | Média | Alto | Invalidação por evento e validade curta |
| Vazamento por link compartilhado | Média | Médio | Só leitura, token forte, expiração e revogação |
| Convite para e-mail errado | Média | Médio | Vincular ao e-mail verificado |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Revogar editor | Proprietária remove o editor | Operações e downloads do editor rejeitados em até 60 s |
| Link expirado | Acesso após a expiração | Recusado |
