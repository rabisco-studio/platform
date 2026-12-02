# SPEC-021: Protocolo de sincronização (ADR-008, ADR-009)

**Status:** requirements:draft
**Área:** contracts
**Release:** R2
**Rigor:** anchored
**Tags:** contract, format, security
**ADRs:** ADR-008, ADR-009, ADR-010, ADR-014, ADR-017
**Depende de:** SPEC-003 (operações e HLC); SPEC-002 (log local); SPEC-019 (documentos, `head_seq`); SPEC-020 (blobs); SPEC-018 (autorização)
**Requisitos globais:** RF-08.2, RF-08.4, RF-08.5, RNF-02.5, RNF-10

---

## 1. Overview

Esta spec define o protocolo de sincronização: como os clientes enviam e recebem operações imutáveis e idempotentes (ADR-009), como o servidor as ordena e distribui sem interpretá-las (P-05) e como cada cliente reconcilia deterministicamente. A edição é sempre local primeiro (P-02, ADR-008); a sincronização é assíncrona, retomável e tolerante à falta de rede. O R2 sincroniza um usuário entre seus dispositivos; a colaboração em tempo real é da SPEC-024 (R3).

## 2. Goals

- Sincronizar o documento entre dispositivos sem perder nenhuma operação confirmada.
- Permitir editar offline e reconciliar ao reconectar.
- Manter o servidor sem conhecimento da cena.
- Expor SLIs de sincronização.

## 3. Non-Goals

- Sem colaboração em tempo real, cursores e presença: SPEC-024.
- Sem resolução de conflito no servidor: a reconciliação é determinística nos clientes (ADR-009).
- Sem concorrência raster na mesma camada antes do spike da Fase 6 (ADR-010).
- Sem criptografia ponta a ponta.

## 4. Plataformas e dispositivos de referência

| Plataforma | Comportamento | Dispositivo de referência |
|-----------|---------------|--------------------------|
| Core (`sync-engine`) e backend (`sync`) | Fila local, push, pull e reconciliação | Desktop de referência e ambiente de homologação |

## 5. User Stories

### US-001 — Editar em dois dispositivos
**Como** ilustradora, **quero** pintar no tablet e continuar no desktop, **para** não perder o fio.
- **AC-001 [BEH]:** As operações feitas em um dispositivo aparecem no outro após a sincronização, na mesma ordem.

### US-002 — Trabalhar sem internet
**Como** estudante, **quero** editar offline e sincronizar depois, **para** não depender da rede.
- **AC-002 [BEH]:** Operações feitas offline são enviadas ao reconectar, sem duplicação nem perda.

## 6. Requisitos Funcionais

### FR-001 (Must) [CONF]
**Cobre:** RF-08.2
O SISTEMA DEVE usar um envelope de operação definido em `contracts/document-format/operation.json` (identificador, HLC, dispositivo, documento, carga opaca, referências de blobs), e o servidor DEVE atribuir a cada operação aceita um número de ordem monotônico por documento (`server_seq`), sem interpretar a carga.

### FR-002 (Must) [BEH]
**Cobre:** RF-08.5, RNF-02.5
O SISTEMA DEVE aceitar o envio de lotes de operações de forma idempotente: reenviar uma operação já aceita NÃO DEVE duplicá-la nem alterar a ordem.

### FR-003 (Must) [BEH]
**Cobre:** RF-08.2
O SISTEMA DEVE entregar as operações aceitas por leitura paginada a partir de um cursor (`since_seq`), por dispositivo.

### FR-004 (Must) [BEH]
**Cobre:** RF-08.4, RF-08.5
O SISTEMA DEVE manter, no cliente, uma fila persistente de operações pendentes, gravada localmente antes de qualquer tentativa de envio (P-02), com reenvio com recuo exponencial e retomada após reinício.

### FR-005 (Must) [BEH]
**Cobre:** RF-08.5, RNF-02.5
O SISTEMA DEVE reconciliar operações remotas no cliente de forma determinística, aplicando as regras de conflito da ADR-009, de modo que os dispositivos convirjam ao mesmo estado a partir do mesmo conjunto de operações.

### FR-006 (Must) [BEH]
**Cobre:** RF-08.2
O SISTEMA DEVE exigir que os blobs referenciados por uma operação existam antes de aceitá-la, verificando as referências declaradas no envelope sem interpretar a carga.

### FR-007 (Must) [BEH]
**Cobre:** RF-08.2
O SISTEMA DEVE autorizar cada lote de operações contra as permissões do documento (P-10) e rejeitar lotes de dispositivos revogados.

### FR-008 (Must) [BEH]
**Cobre:** RNF-10
O SISTEMA DEVE expor os SLIs de sincronização: latência de confirmação, atraso por dispositivo, taxa de conflitos, falhas de upload e fila pendente.

### FR-009 (Should) [BEH]
**Cobre:** RF-08.2
O SISTEMA DEVERIA permitir a compactação do log por instantâneos (SPEC-019), preservando a capacidade de reconstruir o documento e a auditoria.

## 7. Requisitos Não Funcionais

### NFR-001 [PERF]
**Cobre:** RNF-02.5
A reconciliação de 1.000 operações DEVE completar em ≤ 10 s no desktop de referência, com 0 operações confirmadas perdidas.

### NFR-002 [PERF]
**Cobre:** RF-08.5
A confirmação de um lote de até 100 operações DEVE responder em p95 ≤ 500 ms.

### NFR-003 [BEH]
**Cobre:** RNF-02.5
A suíte de convergência DEVE passar com 100% dos vetores de `contracts/conformance/operations/`, em Rust e em Java.

## 8. Restrições

- O servidor só ordena, autoriza e distribui; nunca interpreta a cena (P-05).
- Operações imutáveis e idempotentes (P-03).
- Persistir localmente antes de confirmar qualquer alteração (P-02).
- Entrada prevista nunca vai ao log nem à rede (P-09).
- Mudanças em `operation.json` seguem o fluxo de contratos (P-06, P-07).

## 9. Decisões de Produto

- **D-001:** O R2 sincroniza dispositivos do mesmo usuário; a colaboração é do R3.
- **D-002:** A reconciliação é determinística nos clientes; o servidor nunca resolve conflito.
- **D-003:** O envelope carrega as referências de blobs em campo próprio, para o servidor verificá-las sem interpretar a carga.

## 10. Implementation FAQ

- **Q-001 (aberta):** O envelope atual de operação tem o campo de referências de blobs e o `server_seq`? Se faltarem, abre-se uma Change Request em `contracts/document-format/operation.json` (classe C3) antes do formato v1.0.0. **Impacto:** SPEC-003 e SPEC-002. **Quem responde:** arquiteto de contratos. Bloqueia `design:approved`.
- **Q-002:** Como o cliente sabe que o servidor ordenou? **R:** Pelo `server_seq` devolvido na confirmação; o cliente guarda o cursor.

## 11. Métricas de Sucesso

- 0 operações confirmadas perdidas.
- Convergência em 100% dos vetores.
- Atraso de sincronização por dispositivo monitorado.

## 12. Riscos

| Risco | Probabilidade | Impacto | Mitigação |
|-------|--------------|---------|-----------|
| Divergência entre Rust e Java na conformance | Média | Alto | Vetores comuns executados nas duas linguagens |
| Log cresce sem compactação | Alta | Médio | Instantâneos e retenção (SPEC-019) |
| Envelope sem os campos necessários | Média | Alto | Change Request antes do formato v1.0.0 |

## 13. Exemplos Concretos

| Cenário | Entrada | Resultado esperado |
|---------|---------|-------------------|
| Reenvio de lote | Mesmo `op_id` enviado duas vezes | Uma única operação aceita |
| Offline por uma hora | 300 operações pendentes | Enviadas ao reconectar; servidor devolve `server_seq` |
| Dois dispositivos editam o nome do nó | Valores diferentes | LWW por HLC; empate por `device_id` |
