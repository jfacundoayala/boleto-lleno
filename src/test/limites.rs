//! Lo que el contrato rechaza.

use super::*;
use crate::constants::{VALOR_MAXIMO, VALOR_MINIMO};
use crate::storage::{self, DataKey};
use crate::{BoletoLleno, BoletoLlenoClient, Error, Estado};

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn un_boleto_de_menos_de_1_xlm_falla() {
    let p = preparar();
    p.env.register(BoletoLleno, (&p.productor, &p.medidor, VALOR_MINIMO - 1));
}

#[test]
fn un_boleto_de_1_xlm_justo_sirve() {
    let p = preparar();
    let id = p.env.register(BoletoLleno, (&p.productor, &p.medidor, VALOR_MINIMO));
    assert_eq!(BoletoLlenoClient::new(&p.env, &id).datos().valor, VALOR_MINIMO);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn un_boleto_de_mas_de_10_000_xlm_falla() {
    let p = preparar();
    p.env.register(BoletoLleno, (&p.productor, &p.medidor, VALOR_MAXIMO + 1));
}

#[test]
fn un_boleto_de_10_000_xlm_justo_sirve() {
    let p = preparar();
    let id = p.env.register(BoletoLleno, (&p.productor, &p.medidor, VALOR_MAXIMO));
    assert_eq!(BoletoLlenoClient::new(&p.env, &id).datos().valor, VALOR_MAXIMO);
}

#[test]
fn cero_boletos_falla() {
    let p = preparar();
    p.contrato.cargar(&5);
    assert_eq!(p.contrato.try_cargar(&0), Err(Ok(Error::CantidadInvalida)));
    assert_eq!(p.contrato.try_retirar(&0), Err(Ok(Error::CantidadInvalida)));
    let r = p.contrato.try_entregar(&1, &p.rosa, &0);
    assert_eq!(r, Err(Ok(Error::CantidadInvalida)));
}

// Se cortó la señal y el medidor mandó dos veces la misma entrega: vale una.
#[test]
fn la_misma_entrega_no_cuenta_dos_veces() {
    let p = preparar();
    p.contrato.cargar(&10);
    p.contrato.entregar(&1, &p.rosa, &3);
    let r = p.contrato.try_entregar(&1, &p.rosa, &3); // repetida
    assert_eq!(r, Err(Ok(Error::NumeroInvalido)));
    let r = p.contrato.try_entregar(&3, &p.rosa, &3); // se saltó la 2
    assert_eq!(r, Err(Ok(Error::NumeroInvalido)));
    assert_eq!(p.contrato.boletos(&p.rosa), 3);
}

// Los números son parte del trato con quien usa el contrato: no pueden cambiar.
#[test]
fn los_errores_tienen_numero_fijo() {
    assert_eq!(Error::ValorInvalido as u32, 1);
    assert_eq!(Error::CantidadInvalida as u32, 2);
    assert_eq!(Error::SinLibres as u32, 3);
    assert_eq!(Error::NumeroInvalido as u32, 4);
    assert_eq!(Error::RecolectorInvalido as u32, 5);
    assert_eq!(Error::NadaParaCobrar as u32, 6);
    assert_eq!(Error::MedidorInvalido as u32, 7);
    assert_eq!(Error::DemasiadosBoletos as u32, 8);
    assert_eq!(Error::NoIniciado as u32, 9);
}

#[test]
fn el_contrato_no_puede_ser_recolector() {
    let p = preparar();
    p.contrato.cargar(&5);
    let r = p.contrato.try_entregar(&1, &p.contrato.address, &1);
    assert_eq!(r, Err(Ok(Error::RecolectorInvalido)));
}

// Una carga imposible falla entera, con su error y sin tocar la cuenta de boletos.
#[test]
fn una_carga_gigante_falla_sin_cambiar_nada() {
    let p = preparar();
    p.contrato.cargar(&1);
    assert_eq!(p.contrato.try_cargar(&u32::MAX), Err(Ok(Error::DemasiadosBoletos)));
    assert_eq!(p.contrato.estado().libres, 1);
    assert!(p.lleno());
}

// Libres y entregados juntos no pasan de u32. Si pasaran, una entrega válida abortaría.
#[test]
fn libres_y_entregados_juntos_no_pasan_de_u32() {
    let p = preparar();
    let plata = VALOR * i128::from(u32::MAX);
    let banco = cuenta_con_xlm(&p.env, 3, plata);
    p.xlm.transfer(&banco, &p.productor, &plata);
    p.contrato.cargar(&u32::MAX);
    p.contrato.entregar(&1, &p.rosa, &u32::MAX);

    assert_eq!(p.contrato.try_cargar(&1), Err(Ok(Error::DemasiadosBoletos)));
    assert_eq!(p.contrato.estado(), Estado { libres: 0, entregados: u32::MAX, ultima: 1 });
    assert!(p.lleno());
}

// Los estados de acá no se alcanzan con boletos reales: se fuerzan para ver que
// el contrato devuelve un error con número en vez de abortar.
#[test]
fn una_cuenta_en_el_tope_no_hace_abortar_la_entrega() {
    let p = preparar();
    p.contrato.cargar(&1);
    let forzar = |estado: Estado| {
        p.env.as_contract(&p.contrato.address, || storage::guardar_estado(&p.env, &estado));
    };

    p.env.as_contract(&p.contrato.address, || {
        storage::guardar_boletos(&p.env, &p.rosa, u32::MAX);
    });
    let r = p.contrato.try_entregar(&1, &p.rosa, &1); // los de Rosa
    assert_eq!(r, Err(Ok(Error::DemasiadosBoletos)));

    forzar(Estado { libres: 1, entregados: u32::MAX, ultima: 0 });
    let r = p.contrato.try_entregar(&1, &p.luis, &1); // los entregados
    assert_eq!(r, Err(Ok(Error::DemasiadosBoletos)));

    forzar(Estado { libres: 1, entregados: 0, ultima: u32::MAX });
    let r = p.contrato.try_entregar(&0, &p.luis, &1); // no hay número después del último
    assert_eq!(r, Err(Ok(Error::NumeroInvalido)));
    assert_eq!(p.contrato.boletos(&p.luis), 0);
}

// Datos y Estado los guarda el constructor. Si faltaran, el error tiene número.
#[test]
fn sin_sus_datos_el_contrato_falla_con_error() {
    let p = preparar();
    p.env.as_contract(&p.contrato.address, || {
        let s = p.env.storage().instance();
        s.remove(&DataKey::Datos);
        s.remove(&DataKey::Estado);
    });
    assert_eq!(p.contrato.try_datos(), Err(Ok(Error::NoIniciado.into())));
    assert_eq!(p.contrato.try_estado(), Err(Ok(Error::NoIniciado.into())));
    assert_eq!(p.contrato.try_cargar(&1), Err(Ok(Error::NoIniciado)));
}
