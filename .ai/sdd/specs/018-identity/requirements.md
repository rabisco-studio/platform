# SPEC-018: Identidade e autenticação

**Status:** requirements:draft
**Área:** backend
**Release:** R2
**Rigor:** anchored
**Tags:** security, privacy
**ADRs:** ADR-005, ADR-018, ADR-014
**Depende de:** SPEC-022 (TLS, auditoria, observabilidade, privacidade); DEC-006 (política das lojas para login Google e Apple)
**Requisitos globais:** RF-01.1, RF-01.2, RF-01.3, RF-01.4, RF-01.5, RF-01.6, RF-01.7, RNF-04.2, RNF-04.3, RNF-04.6

---

## 1. Overview

Esta spec define o módulo de identidade do backend: cadastro e login por e-mail e senha e por provedores externos (Google e Apple), recuperação de senha, perfil, sessões e dispositivos, preferências e o modelo de autorização por permissões. Emite tokens de acesso de vida curta e tokens de renovação rotativos, revogáveis. O editor continua funcionando integralmente sem conta (offline-first, ADR-008).

## 2. Goals

- Autenticar usuários com segurança.
- Permitir gerenciar perfil, sessões e preferências.
- Fornecer a base de autorização usada por documentos, compartilhamento e colaboração.

## 3. Non-Goals

- Sem autenticação obrigatória para usar o editor local (R1 não tem conta).
- Sem login corporativo (SSO e SAML) no R2.
- Sem autenticação multifator no R2, a decidir depois; o modelo a deixa possível.
- Sem permissões por documento: SPEC-023.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Backend (Java e Spring Boot, modular monolith) | Módulo do backend atrás de API HTTPS | Ambiente de desenvolvimento e de homologação (a definir; DEC-005) |

## 5. User Stories

### US-001 — Criar conta e entrar
**Como** ilustradora, **quero** criar conta e entrar no meu celular e no meu computador, **para** acessar meus documentos.
- **AC-001 [BEH]:** O cadastro exige e-mail verificado; o login devolve tokens de acesso e de renovação.

### US-002 — Controlar meus dispositivos
**Como** usuária, **quero** ver e encerrar sessões, **para** proteger minha conta.
- **AC-002 [BEH]:** Encerrar uma sessão invalida os tokens daquele dispositivo em até 60 s.

## 6. Requisitos Funcionais

### FR-001 (Must) [BEH]
**Cobre:** RF-01.1, RF-01.2
O SISTEMA DEVE permitir cadastro e login por e-mail e senha, com verificação do e-mail antes de liberar sincronização.

### FR-002 (Must) [BEH]
**Cobre:** RNF-04.2
O SISTEMA DEVE armazenar senhas apenas como hash com função lenta e salt por usuário (Argon2id), aplicar política mínima de senha e proteger o login contra tentativas em massa.

### FR-003 (Must) [BEH]
**Cobre:** RNF-04.6, RF-01.1
O SISTEMA DEVE emitir tokens de acesso de vida curta e tokens de renovação rotativos, e DEVE permitir revogá-los.

### FR-004 (Must) [BEH]
**Cobre:** RF-01.3
O SISTEMA DEVE permitir login com provedores externos (Google e Apple) por OpenID Connect, em conformidade com as políticas das lojas (DEC-006).

### FR-005 (Must) [BEH]
**Cobre:** RF-01.4
O SISTEMA DEVE permitir recuperar a senha por e-mail, com token de uso único e expiração curta, sem revelar se o e-mail existe.

### FR-006 (Must) [BEH]
**Cobre:** RF-01.5
O SISTEMA DEVE permitir editar o perfil (nome, avatar, e-mail com nova verificação) e solicitar a exclusão da conta, encaminhada ao fluxo de privacidade (SPEC-022).

### FR-007 (Must) [BEH]
**Cobre:** RF-01.6, RNF-04.6
O SISTEMA DEVE listar as sessões e os dispositivos conectados e permitir encerrar qualquer um, invalidando seus tokens em até 60 s.

### FR-008 (Should) [BEH]
**Cobre:** RF-01.7
O SISTEMA DEVERIA armazenar as preferências pessoais do usuário (chave e valor versionados) e entregá-las em todos os dispositivos.

### FR-009 (Must) [BEH]
**Cobre:** RNF-04.3
O SISTEMA DEVE expor um modelo de autorização por permissões, verificado no servidor, que os demais módulos consultam por uma interface única.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RF-01.2
O login DEVE responder em p95 ≤ 500 ms com a carga da etapa vigente.

### NFR-002 [BEH]
**Cobre:** RNF-04.6
Tokens revogados DEVEM deixar de ser aceitos em ≤ 60 s.

### NFR-003 [BEH]
**Cobre:** RNF-04.2
Senhas e tokens NÃO DEVEM aparecer em logs, traces ou auditoria.

## 8. Restrições

- Permissões são verificadas no servidor (P-10).
- Credenciais nunca em texto claro; segredos fora do repositório (SPEC-022).
- O editor local funciona sem conta (ADR-008).
- Provedores externos: confirmar as exigências das lojas antes de implementar (DEC-006).

## 9. Decisões de Produto

- **D-001:** Tokens de acesso curtos e renovação rotativa.
- **D-002:** Argon2id para senhas.
- **D-003:** Autorização única por interface, para a SPEC-023 reutilizar.

## 10. Implementation FAQ

- **Q-001 (aberta):** As políticas das lojas permitem oferecer só e-mail e senha em iOS? A Apple exige oferecer login com Apple quando há login de terceiros (DEC-006); a pesquisa ocorre antes do design. **Impacto:** F4. **Quem responde:** TL backend.
- **Q-002:** O usuário pode usar o app sem conta? **R:** Sim; a conta só é necessária para a nuvem.

## 11. Métricas de Sucesso

- 0 credenciais em logs.
- p95 do login ≤ 500 ms.
- 100% dos eventos de autenticação auditados.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Política das lojas para login externo | Média | Alto | DEC-006 antes do design |
| Enumeração de contas | Média | Médio | Respostas uniformes e limite de taxa |
| Roubo de token de renovação | Baixa | Alto | Rotação e detecção de reuso |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Reuso de token de renovação | Token antigo reutilizado | Sessão inteira revogada e evento auditado |
| Recuperação com e-mail inexistente | Pedido | Resposta igual à de e-mail existente |
