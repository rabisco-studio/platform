# SPEC-022: Fundação do backend: segurança, observabilidade, privacidade, escalabilidade

**Status:** requirements:draft
**Área:** backend
**Release:** R2
**Rigor:** anchored
**Tags:** security, privacy, contract
**ADRs:** ADR-005, ADR-017, ADR-018, ADR-014
**Depende de:** — (fundação do backend; as demais specs do R2 dependem desta). Decisão DEC-005 (provedor de nuvem) e pergunta de produto nº 5 (região dos dados)
**Requisitos globais:** RNF-04.1, RNF-04.4, RNF-04.5, RNF-04.7, RNF-04.8, RNF-05.1, RNF-05.2, RNF-05.4, RNF-05.5, RNF-05.6, RNF-09, RNF-10

---

## 1. Overview

Esta spec define a fundação do backend do R2: o esqueleto do modular monolith em Java e Spring Boot com fronteiras de módulo verificadas, a segurança de transporte e de repouso, a proteção contra abuso, a auditoria, a observabilidade, a privacidade (LGPD e GDPR desde o desenho), o processamento assíncrono e as bases de escalabilidade. O backend nunca interpreta a cena: só ordena, autoriza e distribui (P-05).

## 2. Goals

- Criar a base técnica comum sobre a qual identidade, documentos, upload e sincronização são construídos.
- Cumprir os requisitos de segurança, privacidade e observabilidade antes de qualquer dado de usuário na nuvem.
- Permitir crescimento progressivo e escalabilidade horizontal sem reescrever.

## 3. Non-Goals

- Sem microsserviços: modular monolith (ADR-005).
- Sem criptografia ponta a ponta prometida (product.md; ADR-018).
- Sem Redis e RabbitMQ até haver necessidade concreta (tech-stack, regra 4).
- Sem lógica de cena no servidor (P-05).

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Backend (Java e Spring Boot, modular monolith) | Módulo do backend atrás de API HTTPS | Ambiente de desenvolvimento e de homologação (a definir; DEC-005) |

## 5. User Stories

### US-001 — Proteger os dados
**Como** usuária, **quero** que meus documentos fiquem protegidos, **para** confiar a eles meu trabalho.
- **AC-001 [BEH]:** Toda comunicação usa HTTPS e dados sensíveis são criptografados em repouso.
- **AC-002 [BEH]:** Acessos relevantes ficam em uma trilha de auditoria separada dos logs.

### US-002 — Exercer direitos de titular
**Como** titular de dados, **quero** acessar, exportar e excluir meus dados, **para** exercer meus direitos legais.
- **AC-003 [BEH]:** Pedidos de acesso, portabilidade e exclusão são atendidos dentro dos prazos documentados.

## 6. Requisitos Funcionais

### FR-001 (Must) [CONF]
**Cobre:** RNF-05.1, RNF-05.6
O SISTEMA DEVE ser um modular monolith com módulos de fronteira explícita em `com.rabisco.platform.<modulo>`, com dependências entre módulos verificadas por teste automatizado e componentes de aplicação sem estado.

### FR-002 (Must) [BEH]
**Cobre:** RNF-04.1
O SISTEMA DEVE aceitar apenas HTTPS (TLS atual), com HSTS e cabeçalhos de segurança, e rejeitar conexões sem TLS.

### FR-003 (Must) [BEH]
**Cobre:** RNF-04.5, RNF-04.4
O SISTEMA DEVE criptografar em repouso os dados sensíveis do banco relacional e dos blobs, e gerir segredos fora do código e do repositório.

### FR-004 (Must) [BEH]
**Cobre:** RNF-04.7
O SISTEMA DEVE proteger as APIs contra abuso: limites de taxa por usuário e por IP, limites de tamanho de requisição e validação rigorosa de entrada.

### FR-005 (Must) [BEH]
**Cobre:** RNF-04.8, RNF-10
O SISTEMA DEVE manter uma trilha de auditoria de operações relevantes (autenticação, permissões, compartilhamento, exclusão, restauração), separada dos logs da aplicação e com retenção própria.

### FR-006 (Must) [BEH]
**Cobre:** RNF-10
O SISTEMA DEVE emitir traces, métricas e logs com OpenTelemetry e expor endpoints de saúde, incluindo os SLIs de sincronização definidos na ADR-017.

### FR-007 (Must) [BEH]
**Cobre:** RNF-09
O SISTEMA DEVE implementar os direitos do titular (acesso, portabilidade, correção e exclusão), a retenção documentada, o registro de base legal por tipo de dado e a residência de dados por workspace, e NÃO DEVE usar conteúdo de usuário para treinar modelos.

### FR-008 (Should) [BEH]
**Cobre:** RNF-05.4
O SISTEMA DEVERIA processar de forma assíncrona operações pesadas (exportações no servidor, exclusões, coleta de blobs órfãos), com fila persistente, reexecução e idempotência.

### FR-009 (Must) [PERF]
**Cobre:** RNF-05.2
O SISTEMA DEVE suportar o crescimento progressivo de usuários e documentos com teste de carga contínuo e metas por etapa.

### FR-010 (Should) [BEH]
**Cobre:** RNF-05.5
O SISTEMA DEVERIA distribuir blobs estáticos por CDN, sem alterar a autorização.

## 7. Requisitos Não Funcionais

### NFR-001 [BEH]
**Cobre:** RNF-04.1, RNF-04.5
Uma varredura automatizada NÃO DEVE encontrar endpoints sem TLS nem dados sensíveis em texto claro em repouso.

### NFR-002 [BEH]
**Cobre:** RNF-09
A DPIA DEVE estar concluída e aprovada antes de qualquer dado real de usuário entrar no sistema.

### NFR-003 [PERF]
**Cobre:** RNF-05.2
O sistema DEVE sustentar a carga da etapa vigente (a definir com o PO) com p95 de API ≤ 500 ms.

## 8. Restrições

- O servidor nunca interpreta a cena: só ordena, autoriza e distribui (P-05).
- Permissões são verificadas no servidor (P-10).
- O core Rust não depende de backend nem de nuvem (P-01); o backend consome o contrato.
- Clientes REST e WebSocket são gerados dos contratos (conventions.md).
- Redis e RabbitMQ só entram com necessidade concreta.
- DPIA antes do R2; o conteúdo do usuário nunca é usado para treinar modelos (ADR-018).

## 9. Decisões de Produto

- **D-001:** Modular monolith com módulos: identity, documents, blobs, sync, sharing, collab (R3), comments (R3) e platform (comum).
- **D-002:** Fila de tarefas no banco relacional no R2.
- **D-003:** Auditoria e logs de aplicação são armazenados e retidos separadamente.

## 10. Implementation FAQ

- **Q-001 (aberta):** Qual o provedor de nuvem e a região principal dos dados (DEC-005 e pergunta de produto nº 5)? O padrão recomendado é adiar o provedor e manter a aplicação agnóstica (S3-compatível), com região na UE e, havendo público no Brasil, outra região no Brasil. **Impacto:** residência de dados, custos e termos de uso. **Quem responde:** PO e arquiteto. Bloqueia `design:approved`.
- **Q-002:** E o login e as permissões? **R:** Identidade e autorização são da SPEC-018; esta spec fornece a base (TLS, auditoria, observabilidade).

## 11. Métricas de Sucesso

- 0 achados críticos na varredura de segurança antes do R2.
- DPIA aprovada e arquivada.
- Cobertura de traces e métricas em 100% dos módulos.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Fronteiras de módulo corroídas | Média | Médio | Teste de arquitetura no CI |
| Custo de telemetria | Média | Médio | Amostragem e retenção definidas |
| Região e provedor indefinidos atrasam o R2 | Média | Alto | Q-001 respondida cedo |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Requisição HTTP | Cliente sem TLS | Conexão recusada |
| Excesso de requisições | 1.000 requisições por minuto de um IP | Respostas 429 com cabeçalho de espera |
| Pedido de exclusão | Titular pede excluir a conta | Fila de exclusão; conclusão dentro do prazo documentado |
