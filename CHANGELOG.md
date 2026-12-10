# Cambios

## Sin publicar

Arreglos de la revisión del 10/12/2026. Todavía no están en Testnet: llegan con el próximo despliegue.

- `cargar` controla que libres más entregados entre en un `u32`. Si no entra, falla con el error 8 `DemasiadosBoletos` en vez de abortar, y así ninguna entrega válida puede pasarse después.
- `entregar` suma con `checked_add`: con una cuenta en el tope devuelve un error con número (8, o 4 si ya no hay número de entrega siguiente) en vez de abortar.
- Si faltan los datos del constructor, el contrato falla con el error 9 `NoIniciado` en vez de un `unwrap`.
- Las consultas `estado`, `datos` y `boletos` también renuevan el tiempo de vida del contrato.
- El README explica qué pasa si la red sube la reserva mínima, con un test que lo muestra.

## 3.0.0

Contrato en Testnet: `CBWS4OR7LPKIK6TTYCTGWP2X2Y24VKSLAC6ALWIAUREGMYPKMKXPLAYC`

- `entregar` y `retirar` revisan primero la cantidad, igual que `cargar`.
- Los módulos son privados. Hacia afuera solo sale lo que exporta `lib.rs`.
- La versión queda atada a su código, con compilado verificado.

## 2.0.0

Contrato en Testnet: `CBZ47VWCFR2MP6SOQEJVVP3L2XXDIK3IMST5MEQFMBFZOCD7QVXCEYIQ`

- La moneda es siempre XLM. Ya no se elige al publicar.
- El productor puede cambiar el medidor.
- El contrato se separa en módulos.
- Pruebas con pasos al azar.

## 1.0.0

Contrato en Testnet: `CCKXXTVEZXKXANOEJBYKLSBWOLR5CZ72I4KBJY27QIN3DKAK6BSXIHOI`

- Primera versión: cargar, entregar, cobrar y retirar.
