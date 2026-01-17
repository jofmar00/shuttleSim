use std::{collections::HashMap, sync::{Arc, Mutex}};

use crate::modules::utils::shared_types::{SharedShuttle, SharedWarehouse};
use rand::Rng;
#[derive(serde::Serialize)]
pub struct WarehouseRow {
    max_pallets: u32,
    pallets: u32,
    shuttle_position: u32,
    shuttle: SharedShuttle,
}


impl WarehouseRow {
    pub fn new(max_pallets: u32, shuttle: SharedShuttle) -> Self {
        Self {
            pallets: rand::thread_rng().gen_range(1..=9),  
            shuttle_position: 0, 
            max_pallets, 
            shuttle 
        }
    }

    // Añade un pallet y devuelve la posicion en la que lo ha añadido
    pub fn add_pallet(&mut self) -> u32 {
        let mut position = self.pallets + 1;
        if position > self.max_pallets {
            position = self.max_pallets;
        } 
        
        self.pallets = position;
        return self.max_pallets - position;
    } 

    pub fn move_shuttle(&mut self, position: u32) {
        if position < self.max_pallets {
            self.shuttle_position = position;
        }
        else {
            self.shuttle_position = self.max_pallets;
        }
    }


}

pub struct Warehouse {
    // Mapa de filas, indexado por numero de fila
    pub rows: HashMap<u32, WarehouseRow>
}

impl Warehouse {
    pub fn new(rows: HashMap<u32, WarehouseRow>) -> SharedWarehouse {
        Arc::new(Mutex::new(Self {
            rows
        }))
    }
}
