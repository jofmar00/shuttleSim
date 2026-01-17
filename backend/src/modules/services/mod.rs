use std::collections::HashMap;
use crate::modules::utils::shared_types::ShuttleRegister;

pub mod autosat;

/// Las estructuras de datos `ShuttleService` representa una capa intermedia entre los clientes Modbus y los shuttles con 
/// los que se intentan comunicar. El objetivo de este servicio es por una parte antender a los clientes, como 
/// también asegurar la exclusión mutua entre clientes que intenten acceder a un mismo Shuttle.
/// Cualquier servicio que esté asociado a un Shuttle deberá implementar los siguientes campos
/// 
/// `ShuttleStates` Conjunto de estados por los cuales puede pasar el Shuttle
/// `ShuttleMissions` Conjunto de acciones / ordenes que el Shuttle puede ejecutar 
pub trait ShuttleService {
    type ShuttleState;
    type ShuttleMissions;

    fn registers() -> HashMap<u16, ShuttleRegister>;
    fn get_initial_state() -> Self::ShuttleState;
    fn dispatch_write();
}