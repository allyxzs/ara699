//! ARA 699 Central Suprema de Automações — hub final da família 6xx.
//! Catálogo completo (600–698), busca sem acento, estatísticas, estado
//! simulado rotulado e sonda real só em 127.0.0.1, a pedido.

pub mod catalogo;
pub mod grafico;
pub mod json;
pub mod web;

pub const PORTA: u16 = 6990;
pub const VERSAO: &str = "ara699 1.0.0";
