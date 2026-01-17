use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::{collections::HashMap};
use std::sync::Arc;
use log::warn;
use serde::Serialize;
use tokio_modbus::ExceptionCode;

use crate::modules::domain::shuttle::types::{ShuttleMission, ShuttleState};
use crate::modules::utils::shared_types::{SharedShuttle, ShuttleRegister, ShuttleRegisterType};


// Contador global estático
static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

#[derive(Debug, Clone, Serialize)]
pub struct Shuttle {
    pub id: usize,
    registers: HashMap<u16, ShuttleRegister>,
    pub state: ShuttleState,
    pub mission: Option<ShuttleMission>,
}

impl Shuttle {
    /// Creates a new sharedShuttle
    pub fn new(registers: HashMap<u16, ShuttleRegister>) -> SharedShuttle {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        Arc::new(Mutex::new(Self { 
            id,
            state: ShuttleState::Ready,
            registers,
            mission: None
        }))
    }

    /// Lee `cnt` registros cualesquiera a partir de la direccion `addr`
    pub fn read_registers (&self, addr: u16, cnt: u16) -> Result<Vec<ShuttleRegister>, ExceptionCode> {
        let mut response_values = vec![];
        for i in 0..cnt {
            let reg_addr = addr + i;
            if let Some(r) = self.registers.get(&reg_addr) {
                response_values.push(r.clone());
            }
            else {
                warn!("IllegalDataAddress at shuttle {}, addr {}", self.id, reg_addr);
                return Err(ExceptionCode::IllegalDataAddress);
            }
        } 
        Ok(response_values)
    }

    /// Escribe los valores `values` en los sucesivos registros a partir de la direccion `addr`
    pub fn write_registers(&mut self, addr: u16, values: &[u16]) -> Result<(), ExceptionCode> {
        for (i, value) in values.iter().enumerate() {
            let reg_addr = addr + i as u16;
            if let Some(r) = self.registers.get_mut(&reg_addr) {
                r.value = *value; 
            }
            else {
                warn!("IllegalDataAddress at shuttle {}, addr {}", self.id, reg_addr);
                return Err(ExceptionCode::IllegalDataAddress);
            }
        }
        Ok(())
    }

    /// Lee `cnt` INPUT registers a partir de la direccion `addr`
    pub fn read_input_registers(&self, addr: u16, cnt: u16) -> Result<Vec<u16>, ExceptionCode> {
        let mut response_values = vec![0; cnt.into()];
        for i in 0..cnt {
            let reg_addr = addr + i;
            if let Some(r) = self.registers.get(&reg_addr) {
                if r.register_type != ShuttleRegisterType::InputRegister {
                    warn!("Tying to read_input_registers to a non InputRegister at shuttle {}, addr {}", self.id, reg_addr);
                    return  Err(ExceptionCode::IllegalFunction);
                }
                response_values[i as usize] = r.value;
            }
            else {
                warn!("IllegalDataAddress at shuttle {}, addr {}", self.id, reg_addr);
                return Err(ExceptionCode::IllegalDataAddress);
            }
        } 
        Ok(response_values)
    }

    /// Lee `cnt` HOLDING registers a partir de la direccion `addr`
    pub fn read_holding_registers(&self, addr: u16, cnt: u16) -> Result<Vec<u16>, ExceptionCode> {
        let mut response_values = vec![0; cnt.into()];
        for i in 0..cnt {
            let reg_addr = addr + i;
            if let Some(r) = self.registers.get(&reg_addr) {
                if r.register_type != ShuttleRegisterType::HoldingRegister {
                    warn!("Tying to read_holding_registers to a non HoldingRegister at shuttle {}, addr {}", self.id, reg_addr);
                    return  Err(ExceptionCode::IllegalFunction);
                }
                response_values[i as usize] = r.value;
            }
            else {
                warn!("IllegalDataAddress at shuttle {}, addr {}", self.id, reg_addr);
                return Err(ExceptionCode::IllegalDataAddress);
            }
        } 
        Ok(response_values)
    }

    /// Escribe los valores `values` en los sucesivos registros HOLDING a partir de la direccion `addr`
    pub fn write_holding_registers(&mut self, addr: u16, values: &[u16]) -> Result<(), ExceptionCode> {
        for (i, value) in values.iter().enumerate() {
            let reg_addr = addr + i as u16;
            if let Some(r) = self.registers.get_mut(&reg_addr) {
                // Modbus solo permite la escritura de registros holding
                // Si no escribimos en un holding -> ERROR
                if r.register_type != ShuttleRegisterType::HoldingRegister {
                    warn!("SERVER: Exception::IllegalFunction");
                    return  Err(ExceptionCode::IllegalFunction);
                }
                
                r.value = *value; 
            }
            else {
                warn!("SERVER: Exception::IllegalDataAddress");
                return Err(ExceptionCode::IllegalDataAddress);
            }
        }
        Ok(())
    }

    /// Pone todos los registros a 0 y resetea el estado del shuttle
    pub fn reset(&mut self) {
        self.state = ShuttleState::Ready;
        for (_, register) in self.registers.iter_mut() {
            register.value = 0;
        }
    } 
}
