# Boleto Lleno — un boleto de café que solo se entrega si su plata ya está apartada

> [!NOTE]
> **Por qué existe:** tarea de la **semana 2 del Pura Vida Bootcamp** (Stellar), consigna "Primer contrato inteligente en Stellar". Es un ejercicio del curso, en Testnet.

> Un contrato en Stellar donde el productor aparta la plata antes de medir el café, así ningún recolector recibe un boleto vacío.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/portada-oscura.svg">
  <img src="assets/portada.svg" alt="Boleto Lleno. Ningún boleto de café sin su plata apartada" width="100%">
</picture>

[![Tests](https://github.com/jfacundoayala/boleto-lleno/actions/workflows/tests.yml/badge.svg)](https://github.com/jfacundoayala/boleto-lleno/actions/workflows/tests.yml)

**El problema.** En algunos cafetales de Costa Rica el recolector recibe un boleto o una ficha por cada cajuela que recoge, y después lo cambia por plata. **Ese boleto es una promesa y quien lo recibe no puede ver si la plata está.**

- **La ley pone un plazo.** Prohíbe pagar con vales o fichas. Hace una excepción con el café, donde se acostumbre, si se cambian por dinero dentro de la semana ([Código de Trabajo, artículo 165](https://www.tse.go.cr/pdf/normativa/codigodetrabajo.pdf)).
- **Se sigue usando.** En la finca del CICAFE, el centro de investigaciones en café, dan una ficha por cajuela y "al final de la semana las canjean" para cobrar por depósito ([Mosaico CSI, 2026](https://mosaicocsi.com/2026/04/21/cafe-con-aroma-a-frontera/)). El [Icafé](https://www.icafe.cr/icafe/preguntas-frecuentes/) también nombra los boletos entre las formas de pago más comunes (pregunta 9).
- **La plata podía llegar después.** Antes, muchos productores pequeños daban boletos porque todavía no tenían el efectivo. Lo conseguían cuando les pagaba el beneficiador, por lo general al final de la semana ([Revista Herencia, UCR, 2020](https://archivo.revistas.ucr.ac.cr/index.php/herencia/article/download/43300/43537/)).

No encontré un caso probado de boletos sin pagar y no digo que sea lo común. Lo que busco es que el recolector no tenga que confiar a ciegas. Es para una finca pequeña que ya paga con boletos y puede apartar la plata antes de medir el café, no para todo el sector.

| Hoy se resuelve con | Qué falta |
| :-- | :-- |
| Efectivo al medir | Hay que llevar la plata al cafetal |
| Boleto o ficha | Se puede entregar sin plata detrás y se puede perder |
| Cuaderno | Lo lleva el productor y nadie más lo ve |
| Transferencia | Llega días después |

**El caso de ejemplo.** Es como una caja transparente con llave. El productor mete la plata de 5 boletos. Cuando el medidor le da 3 a Rosa, la plata de esos 3 ya es de ella. El productor solo puede sacar la de los otros 2, y el medidor no puede entregar más boletos de los que tienen plata.

**Pura Vida Bootcamp, tarea "Primer contrato inteligente en Stellar" · Stellar Testnet (Soroban)**

## Links

| | |
| :-- | :-- |
| **Demo en vivo** | **[jfacundoayala.github.io/boleto-lleno](https://jfacundoayala.github.io/boleto-lleno/)**: el estado del contrato, leído en vivo de Testnet. La web solo lee: no firma ni mueve plata |
| Contrato | [`CBWS4OR7LPKIK6TTYCTGWP2X2Y24VKSLAC6ALWIAUREGMYPKMKXPLAYC`](https://stellar.expert/explorer/testnet/contract/CBWS4OR7LPKIK6TTYCTGWP2X2Y24VKSLAC6ALWIAUREGMYPKMKXPLAYC), compilado verificado desde la [release v3.0.0](https://github.com/jfacundoayala/boleto-lleno/releases/tag/v3.0.0_boleto-lleno_cli28.1.0) |
| Demo en la red | [Contrato creado](https://stellar.expert/explorer/testnet/tx/b44c1ecac254f33af95610ae634969bd40c2eab50340c89978f27db18c6e4f91) · [carga](https://stellar.expert/explorer/testnet/tx/02980e603ba46c6e3e43fe398bbffe16912f88ae928be15689c40c72e7585d1c) · [entrega](https://stellar.expert/explorer/testnet/tx/5fc949b94da576506f2360c06742398bbc3b83f7e35b44c069a99c6e4afd9f30) · [retiro](https://stellar.expert/explorer/testnet/tx/f0b96ea8c1cd39b9ac4b92c6e4fd85b91f0ff5e739a1074879c888ecca61ef87) · [cobro](https://stellar.expert/explorer/testnet/tx/afe4666a075b7ea546c2c29ebfddec07dd982e95d28be865f4a10591f388edf3) (recorrido completo abajo) |
| Docs | [Cambios entre versiones](CHANGELOG.md) · [tests](src/test) |

> [!NOTE]
> El contrato desplegado es la versión anterior (v3.0.0); los arreglos de la revisión del 10/12/2026 (errores 8 y 9, consultas que renuevan el contrato) llegan con el próximo despliegue.

## Qué hace

```mermaid
flowchart LR
    P([Productor]) -- "1 cargar" --> C[Contrato]
    M([Medidor]) -- "2 entregar" --> C
    C -- "3 cobrar" --> R([Recolector])
    C -. "4 retirar lo no entregado" .-> P
    P -. "5 cambiar medidor" .-> M

    classDef persona fill:#F4E9DA,stroke:#B59C86,color:#3E2A20
    classDef contrato fill:#55795F,stroke:#3F5F49,color:#FFFFFF
    class P,M,R persona
    class C contrato
```

1. **El productor carga** con `cargar(boletos)`: aparta en el contrato la plata de esos boletos, en XLM.
2. **El medidor entrega** con `entregar(numero, recolector, boletos)`: da boletos a un recolector, solo si hay plata libre para pagarlos. Cada entrega lleva un número, así una entrega repetida falla.
3. **Cualquiera pide el cobro** con `cobrar(recolector)`: cambia los boletos de ese recolector por plata, que solo puede ir a él. Si no tenía cuenta en la red, el cobro se la crea.
4. **El productor retira** con `retirar(boletos)` la plata de los boletos que nadie tiene. Nunca la de los entregados.
5. **El productor cambia el medidor** con `cambiar_medidor(medidor)`, por ejemplo si perdió la clave.

También se puede mirar sin firmar con `boletos`, `estado` y `datos`.

La idea entera está en tres líneas de `entregar` ([src/contract.rs](https://github.com/jfacundoayala/boleto-lleno/blob/v3.0.0/src/contract.rs#L95-L97)):

```rust
if boletos > estado.libres {
    return Err(Error::SinLibres); // acá está la idea: no hay boleto vacío
}
```

Por eso la plata del contrato siempre alcanza para todos los boletos, los libres y los entregados.

<details>
<summary><b>Errores del contrato</b></summary>

| Error | Cuándo pasa |
| :-- | :-- |
| 1 `ValorInvalido` | El boleto vale menos de 1 XLM o más de 10 000 |
| 2 `CantidadInvalida` | Se piden 0 boletos |
| 3 `SinLibres` | No hay tantos boletos con plata |
| 4 `NumeroInvalido` | La entrega está repetida o se saltó una |
| 5 `RecolectorInvalido` | El recolector es el propio contrato |
| 6 `NadaParaCobrar` | Ese recolector no tiene boletos |
| 7 `MedidorInvalido` | El medidor es el propio contrato |
| 8 `DemasiadosBoletos` | Libres y entregados juntos pasarían de 4 294 967 295, el tope de un `u32` |
| 9 `NoIniciado` | Faltan los datos que guarda el constructor (no debería pasar nunca) |

Los errores 8 y 9 son nuevos y todavía no están en el contrato de Testnet ([CHANGELOG.md](CHANGELOG.md)).

</details>

<details>
<summary><b>Decisiones</b></summary>

- **Por qué no pagar directo.** Sería más simple, pero el boleto respeta la costumbre, junta varias entregas en un solo pago y la plata queda apartada desde antes.
- **Por qué cualquiera puede pedir el cobro.** La plata solo puede ir al recolector. Así otra persona puede pedirlo y pagar la comisión de la red.
- **Por qué cada entrega lleva un número.** Si el medidor la manda dos veces por error, la segunda falla.
- **Por qué 1 XLM como mínimo.** Con eso el cobro puede activar la cuenta de quien nunca tuvo una ([CAP-73](https://github.com/stellar/stellar-protocol/blob/master/core/cap-0073.md)). Ese XLM queda de reserva. Alcanza con la reserva de hoy (0,5 XLM, y una cuenta nueva pide el doble). El contrato no puede leer la reserva de la red, así que el mínimo queda fijo y el caso de una reserva más alta está en "Límites". Los ejemplos usan boletos de 2 XLM solo para probar.
- **Por qué solo XLM.** Nadie elige la moneda, así nadie puede armar uno con una moneda falsa.

</details>

**Resultados:**

- **Recorrido completo en Testnet**, con boletos de 2 XLM:

  | Paso | Libres | De Rosa | Resultado |
  | :-- | :-: | :-: | :-- |
  | Se publica con boletos de 2 XLM | 0 | 0 | [Contrato creado](https://stellar.expert/explorer/testnet/tx/b44c1ecac254f33af95610ae634969bd40c2eab50340c89978f27db18c6e4f91) |
  | El productor carga 5 | 5 | 0 | [Entran 10 XLM](https://stellar.expert/explorer/testnet/tx/02980e603ba46c6e3e43fe398bbffe16912f88ae928be15689c40c72e7585d1c) |
  | El medidor le entrega 3 a Rosa | 2 | 3 | [Rosa tiene 3 boletos](https://stellar.expert/explorer/testnet/tx/5fc949b94da576506f2360c06742398bbc3b83f7e35b44c069a99c6e4afd9f30) |
  | El productor quiere retirar 3 | 2 | 3 | Rechazado, error 3 |
  | El productor retira 2 | 0 | 3 | [Vuelven 4 XLM](https://stellar.expert/explorer/testnet/tx/f0b96ea8c1cd39b9ac4b92c6e4fd85b91f0ff5e739a1074879c888ecca61ef87) |
  | El medidor quiere entregar 1 más | 0 | 3 | Rechazado, error 3 |
  | Otra cuenta pide el cobro para Rosa | 0 | 0 | [Le llegan 6 XLM](https://stellar.expert/explorer/testnet/tx/afe4666a075b7ea546c2c29ebfddec07dd982e95d28be865f4a10591f388edf3) |
  | Se pide el cobro otra vez | 0 | 0 | Rechazado, error 6 |

  Los rechazos no tienen link porque la red los frena antes de mandarlos.
- **Una recolectora sin cuenta cobró sin firmar nada.** El productor [cargó 1 boleto](https://stellar.expert/explorer/testnet/tx/b474625641e8791549d4bee98c9dcf20caa2d6a464d462847e09dcd00af07836), el medidor [se lo dio a Ana](https://stellar.expert/explorer/testnet/tx/5b355aa194896b4b9a2f7a014921ec1e84c98a170076edc83ebc229a7446be08) y el [cobro](https://stellar.expert/explorer/testnet/tx/8ac2a38f233e633afbe88babea625b697b99fae560024ad6e92be66a51b25047) [creó su cuenta](https://stellar.expert/explorer/testnet/account/GBSOVBN5TFUASEK6TLDTKPME7O5OSITLUD47RG4UBR7W74WGOEGTVHYO) con 2 XLM.
- **Cambio de medidor probado en la red.** El productor [cargó 4 más](https://stellar.expert/explorer/testnet/tx/8e3213482d86276f38cb976e6e76584e04256811f7e4cd20b618599756b6f599) y [cambió el medidor](https://stellar.expert/explorer/testnet/tx/e1f54140bf09746b3d8b0e9272a307f4f94252cc5945d132e9363a943ccbe4d4). El anterior ya no pudo entregar y el nuevo [le dio 2 a Rosa](https://stellar.expert/explorer/testnet/tx/e5ada3e125e7bc361c937d1483064c2a8b1ada7ed714721ff23fce3a884a3b45). Quedaron 2 boletos libres y 2 de Rosa sin cobrar, para que se vean en la web.
- **40 tests**, en [`src/test`](src/test), que GitHub corre en cada cambio junto con `cargo fmt` y `clippy`. `azar.rs` hace 25 recorridos de 80 pasos donde la plata del contrato siempre coincide con los boletos.
- **Compilado verificado.** GitHub compila el contrato al crear la versión [v3.0.0](https://github.com/jfacundoayala/boleto-lleno/releases/tag/v3.0.0_boleto-lleno_cli28.1.0) y firma de dónde salió. stellar.expert compara el resultado con lo que está en la red y muestra el contrato como verificado, desde el commit [`0541a0b`](https://github.com/jfacundoayala/boleto-lleno/tree/v3.0.0).

## Por qué blockchain

| Pregunta | Respuesta |
| :-- | :-- |
| ¿Quién desconfía de quién? | El recolector no puede ver si la plata de su boleto existe. El productor no quiere que el medidor entregue boletos de más. |
| ¿Qué evento dispara algo on-chain? | Cada carga, entrega, cobro, retiro o cambio de medidor es una llamada al contrato, firmada por quien corresponde. |
| ¿Qué pasa si alguien miente o no cumple? | El medidor no puede entregar boletos sin plata (error 3) ni repetir una entrega (error 4). El productor no puede retirar la plata de boletos entregados. El contrato no mide el café: si el medidor anota de menos, no lo sabe. |
| ¿Quién paga o cobra, y cuánto? | Paga el productor, al cargar: el valor del boleto (entre 1 y 10 000 XLM) por cada boleto. Cobra cada recolector sus boletos por ese valor. Quien pide el cobro paga la comisión de la red. |

Un cuaderno o una planilla los controla el productor; el contrato hace que la plata de cada boleto esté apartada y a la vista de cualquiera antes de que el boleto exista.

## Correr

Hace falta Rust (rustup baja solo la versión del proyecto) y la [Stellar CLI](https://developers.stellar.org/docs/tools/cli).

```bash
git clone https://github.com/jfacundoayala/boleto-lleno
cd boleto-lleno
cargo test
stellar contract build
```

Ver cómo quedó el contrato en Testnet:

```bash
stellar keys generate prueba --network testnet --fund
stellar contract invoke --network testnet --source prueba \
  --id CBWS4OR7LPKIK6TTYCTGWP2X2Y24VKSLAC6ALWIAUREGMYPKMKXPLAYC -- estado
```

Comprobar el compilado de la release:

```bash
gh release download v3.0.0_boleto-lleno_cli28.1.0 -R jfacundoayala/boleto-lleno
sha256sum boleto-lleno_v3.0.0.wasm
# da3d6878439ac63733016239a410f75fa4d9ab77d8df4282dd975cd2f6e8fc98
gh attestation verify boleto-lleno_v3.0.0.wasm -R jfacundoayala/boleto-lleno \
  --signer-repo stellar-expert/soroban-build-workflow
```

Ese hash solo sale del compilado de la release, que le agrega al contrato el dato de qué repo y qué commit lo generó. Un `stellar contract build` local da otro hash.

## Real vs simulado

| Real | Simulado o de prueba |
| :-- | :-- |
| Contrato publicado en Stellar Testnet, con compilado verificado | Testnet: el XLM no tiene valor |
| Cada paso del recorrido es una transacción que se puede abrir | Productor, medidor, Rosa y Ana son cuentas de prueba, no personas |
| Fuentes sobre el uso de boletos en Costa Rica | Boletos de 2 XLM, solo para probar |
| La web lee el estado en vivo de Testnet | No hay finca ni café real detrás |

## Estructura

```text
boleto-lleno
├── src                  el contrato
│   ├── lib.rs           junta los módulos y dice qué se ve desde afuera
│   ├── contract.rs      la interfaz y las reglas
│   ├── storage.rs       leer y guardar datos
│   ├── model.rs         Datos y Estado
│   ├── errors.rs        los errores
│   ├── events.rs        los eventos
│   ├── constants.rs     valores fijos
│   └── test             los tests: flujo, limites, firmas, vista y azar
├── docs                 la web: index.html, estilo.css y app.js
├── assets               la portada
└── .github/workflows    tests en cada cambio y compilado de cada versión
```

Las reglas están todas en `contract.rs`. `storage.rs` es el único que toca los datos guardados y de paso les renueva el tiempo de vida.

## Límites

- No mide el café. Si el medidor anota de menos, el contrato no lo sabe.
- No frena a un medidor cómplice. El daño no pasa de lo que el productor cargó.
- No le da plata a quien no la tiene. Sirve para quien puede apartarla antes.
- No anula un boleto mal entregado ni revisa que la cuenta del recolector esté bien escrita.
- Si el productor pierde su clave, no hay arreglo.
- No paga en colones y el XLM cambia de precio. No alcanza para cumplir la ley por sí solo.
- No devuelve la plata que alguien mande por fuera de `cargar`.
- Si un recolector pasa mucho sin recibir boletos (entre 30 y 120 días), la red archiva los suyos. La plata no se pierde: el cobro los restaura solo, con una comisión un poco mayor.
- Lo mismo vale para el contrato si nadie lo usa en 120 días. Cada carga, entrega, cobro, retiro o cambio de medidor lo renueva, y también una consulta (`estado`, `datos` o `boletos`) mandada como transacción. La web solo simula las consultas, así que no lo renueva.
- Un boleto de 1 XLM alcanza para crear la cuenta del recolector con la reserva de hoy. Si la red la sube, a quien no tiene cuenta el cobro le falla hasta que alguien se la cree por fuera. Sus boletos siguen a su nombre y la plata no se pierde (test `si_la_reserva_sube_el_boleto_espera_a_que_haya_cuenta`). Con boletos de más valor ese margen crece.
- La cuenta de boletos (libres más entregados) no pasa de 4 294 967 295. Una carga que la pase falla con el error 8, sin mover plata.
- Es una práctica en Testnet, sin dinero real y sin auditoría profesional. Las versiones anteriores ([CHANGELOG.md](CHANGELOG.md)) siguen en Testnet pero ya no se usan.

## Licencia

[MIT](LICENSE). Tarea del Pura Vida Bootcamp, hecha por Juan Facundo Ayala.
