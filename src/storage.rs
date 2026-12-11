//! Leer y guardar datos. Cada guardado renueva el tiempo de vida.

use soroban_sdk::{contracttype, panic_with_error, Address, Env};

use crate::constants::{TTL_ESTIRAR_HASTA, TTL_RENOVAR_SI_QUEDAN};
use crate::errors::Error;
use crate::model::{Datos, Estado};

#[contracttype]
pub enum DataKey {
    Datos,            // instance
    Estado,           // instance
    Boletos(Address), // persistent, uno por recolector
}

// Datos y Estado los guarda el constructor: si faltan, es un error con número, no un pánico.
pub fn leer_datos(env: &Env) -> Datos {
    let datos = env.storage().instance().get(&DataKey::Datos);
    datos.unwrap_or_else(|| panic_with_error!(env, Error::NoIniciado))
}

pub fn guardar_datos(env: &Env, datos: &Datos) {
    let s = env.storage().instance();
    s.set(&DataKey::Datos, datos);
    s.extend_ttl(TTL_RENOVAR_SI_QUEDAN, TTL_ESTIRAR_HASTA);
}

pub fn leer_estado(env: &Env) -> Estado {
    let estado = env.storage().instance().get(&DataKey::Estado);
    estado.unwrap_or_else(|| panic_with_error!(env, Error::NoIniciado))
}

pub fn guardar_estado(env: &Env, estado: &Estado) {
    let s = env.storage().instance();
    s.set(&DataKey::Estado, estado);
    s.extend_ttl(TTL_RENOVAR_SI_QUEDAN, TTL_ESTIRAR_HASTA);
}

// Para las consultas: renuevan el tiempo de vida del contrato sin guardar nada.
pub fn renovar_contrato(env: &Env) {
    env.storage().instance().extend_ttl(TTL_RENOVAR_SI_QUEDAN, TTL_ESTIRAR_HASTA);
}

pub fn leer_boletos(env: &Env, recolector: &Address) -> u32 {
    let clave = DataKey::Boletos(recolector.clone());
    env.storage().persistent().get(&clave).unwrap_or(0)
}

pub fn guardar_boletos(env: &Env, recolector: &Address, boletos: u32) {
    let clave = DataKey::Boletos(recolector.clone());
    let s = env.storage().persistent();
    s.set(&clave, &boletos);
    s.extend_ttl(&clave, TTL_RENOVAR_SI_QUEDAN, TTL_ESTIRAR_HASTA);
}

pub fn borrar_boletos(env: &Env, recolector: &Address) {
    env.storage().persistent().remove(&DataKey::Boletos(recolector.clone()));
}
