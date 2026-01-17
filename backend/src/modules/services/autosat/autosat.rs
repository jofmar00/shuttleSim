use std::{collections::HashMap, future, sync::Arc, thread, time::Duration};
use log::{debug, error, info,  warn};
use tokio_modbus::{server::Service, ExceptionCode, Request, Response};
use crate::modules::{domain::shuttle::{shuttle::Shuttle, types::{ShuttleMission, ShuttleState}}, utils::shared_types::{SharedShuttle, SharedWarehouse, ShuttleRegister, ShuttleRegisterType}};


pub struct AutosatService {
    shuttle: SharedShuttle,
    warehouse: SharedWarehouse
}

impl AutosatService {
    pub fn new(shuttle: SharedShuttle, warehouse: SharedWarehouse) -> Self {
        Self { shuttle, warehouse }
    }

    // Registros definidos en el manual de AUTOMHA
    pub fn registers() -> HashMap<u16, ShuttleRegister> {
        HashMap::from([
            (0,  ShuttleRegister { name: "CONTROL_WORD",         register_type: ShuttleRegisterType::InputRegister, value: 0}),
            (1,  ShuttleRegister { name: "MISSION_COMMAND",      register_type: ShuttleRegisterType::InputRegister, value: 0}),
            (2,  ShuttleRegister { name: "MANUAL_COMMAND",       register_type: ShuttleRegisterType::InputRegister, value: 0}),
            (10, ShuttleRegister { name: "STATUS_WORD",          register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (11, ShuttleRegister { name: "RECV_MISSION_COMMAND", register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (12, ShuttleRegister { name: "RECV_MANUAL_COMMAND",  register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (13, ShuttleRegister { name: "LAST_PALLET_POSITION", register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (14, ShuttleRegister { name: "BATTERY_STATUS",       register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (15, ShuttleRegister { name: "SAT_STATUS",           register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (16, ShuttleRegister { name: "CURRENT_POSITION_HIGH",register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (17, ShuttleRegister { name: "CURRENT_POSITION_LOW", register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (18, ShuttleRegister { name: "CURRENT_VELOCITY_HIGH",register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (19, ShuttleRegister { name: "CURRENT_VELOCITY_LOW", register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (20, ShuttleRegister { name: "CURRENT_TORQUE",       register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (21, ShuttleRegister { name: "empty",                register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (22, ShuttleRegister { name: "BUS_VOLTAGE",          register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (23, ShuttleRegister { name: "INPUTS_0_15",          register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (24, ShuttleRegister { name: "INPUTS_16_31",         register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (25, ShuttleRegister { name: "empty",                register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (26, ShuttleRegister { name: "FAULTS_0_15",          register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (27, ShuttleRegister { name: "FAULTS_16_31",         register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (28, ShuttleRegister { name: "ALARMS_0_15",          register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
            (29, ShuttleRegister { name: "ALARMS_16_31",         register_type: ShuttleRegisterType::HoldingRegister, value: 0}),
        ])
    }

    /// Efectua la simulacion del comportamiento del shuttle una vez se han escrito valores en sus registros HOLDING
    fn dispatch_operations(&self, addr: u16, values: &[u16], shuttle: &mut Shuttle) -> Result<(), ExceptionCode> {
        let result_read = shuttle.read_registers(addr,values.len() as u16);
        let registers = match result_read {
            Ok(data) => data,
            Err(_) => return Err(ExceptionCode::IllegalDataAddress), 
        };

        // Para cada una de las escrituras, escribimos y ha salido bien, efectuamos la accion de simulacion
        for i in 0..values.len() {
            let value = values.get(i).unwrap();
            
            // Si no se ha escrito bien, devolvemos el Err()
            shuttle.write_registers(addr + i as u16, &[*value])?;

            let register = registers.get(i).unwrap();
            match register.name {
                "CONTROL_WORD" => self.write_control_word(shuttle, *value), 
                "MISSION_COMMAND" => self.write_mission_command(shuttle, *value),
                "MANUAL_COMMAND" => self.write_manual_command(shuttle, *value),
                _ => error!("Tying to write to register {}, which does not exist", register.name),
            }

        }
        Ok(())
    }

    // ------------------------------------------------------
    // Comportamiento a simular cuando escribimos en los 
    // registros del shuttle
    // ------------------------------------------------------
    fn write_control_word (&self, shuttle: &mut Shuttle, value: u16) {

        // Escribimos el sytem_alive_byte que nos han enviado en el status_word 
        let system_alive_byte = value & 0xFF00;
        let status_word_register = shuttle.read_registers(11, 1).unwrap().into_iter().next().unwrap();
        let mut status_word = status_word_register.value;
        debug!("[Shuttle {}] Writing control word: System_alive_byte {}", shuttle.id, system_alive_byte);
        status_word = system_alive_byte | (status_word & 0x00FF);
        let _ = shuttle.write_registers(11, &[status_word]);

        // Resetear el shuttle
        let reset_bit= value & 1;
        if reset_bit == 1 { 
            info!("[Shuttle {}] Reseteando Shuttle...", shuttle.id);
            shuttle.reset();
        }
    }

    fn write_mission_command(&self, shuttle: &mut Shuttle, value: u16) {
        
        match shuttle.state  {

            // Para el estado READY nos envian un código de mision.
            // Tendremos que pner en el MISSION_COMMAND_ACK el mismo sin opciones
            ShuttleState::Init => {

                // Destructing
                let mission_type = value / 1000;
                let pallet_type = (value / 100) % 10;
                let options = value % 100;
                debug!("[Shuttle {}] Mision {}, Pallet {}, Options {}", shuttle.id, mission_type, pallet_type, options);
                shuttle.mission = AutosatService::get_mission(mission_type, options);
                
                // ACK
                let recv_mission_value = mission_type * 1000 + pallet_type * 100;
                let _ = shuttle.write_registers(11, &[recv_mission_value]);
                
                // Pasamos de estado
                shuttle.state = ShuttleState::Ready;
            }

            // Para el estado Working, esperamos un ACK del cliente.
            // Tendremos que iniciar entonces la mision correspondiente, cuando termine la misión,
            // ponemos en el RECV_COMMAND la mision + tipo_pallet + final_mission_value
            ShuttleState::Ready => {
                // Esperamos ACK
                if value != 9999 {
                    warn!("[Shuttle {}] State starting expects ACK 9999, received {}", shuttle.id, value);
                    return;
                }
                
                shuttle.state = ShuttleState::Working;
            }, 

            ShuttleState::Working => {
                // Ejecutamos mision y cuando termine pasamos al siguiente estado
                let shuttle_clone = Arc::clone(&self.shuttle);
                shuttle.state = self.execute_mission(shuttle);
                thread::spawn(move || {
                    let mut shuttle_thread = shuttle_clone.lock().unwrap();
                    thread::sleep(Duration::from_secs(5));
                    
                    let final_mission_value = 90;
                    let state_value = AutosatService::get_mission_value(&shuttle_thread.mission);
                    let recv_mission_value =  state_value*1000 + 1*100 + final_mission_value;
                    let _ = shuttle_thread.write_registers(11, &[recv_mission_value]);
                });
            },
            // Para la operativa CountingPallet, tenemos que pasar por un estado adicional
            // para devolver el resultado del conteo de pallets.
            ShuttleState::Result => {
                // Pasamos de estado
                shuttle.state = ShuttleState::Finish;
            },

            // Debemos de 
            ShuttleState::Finish => {
                // Si estamos en una operacion con Resultado, nos deberá llegar un ack 
                // del resultado, sino será un ACK de mision
                if shuttle.mission == Some(ShuttleMission::Counting) {
                    // TODO Comprobar mensaje -> ACK result
                }
                else {
                   // TODO Comprobar mensaje -> ACK mision 
                }
            
                // Pasamos de estado
                let _ = shuttle.write_registers(11, &[0]);
                shuttle.mission = None;
                shuttle.state = ShuttleState::FinishACK;
            },
            ShuttleState::FinishACK => {
                if value != 0 {
                    warn!("[Shuttle {}] State FinishACK expect ACK 0, received {}", shuttle.id, value);
                    return;
                }

                shuttle.state = ShuttleState::Ready;
                info!("[Shuttle {}] Ready to accept new mission!", shuttle.id);
            }
        }
        debug!("[Shuttle {}] Reached mission stage {}", shuttle.id, shuttle.state);
    }

    fn write_manual_command(&self, shuttle: &mut Shuttle, value: u16) {
        if let Some(mission) = &shuttle.mission {
            warn!("Tring to send an manual command on shuttle {} while running mission {}", shuttle.id, *mission);
            return;
        }

        let mut manual_mission = "NO MISSION FOUND";
        match value {
            // Lifter UP
            1101 => {
                manual_mission = "Lifter UP";
            },

            // Lifter DOWN
            1102 => {
                manual_mission = "Lifter DOWN";
            },

            // Low speed to positive direction
            1201 => {
                manual_mission = "Low speed to positive direction";
            },

            // Low speed to negative direction
            1202 => {
                manual_mission = "Low speed to negative direction";
            },

            // Fast speed to positive direction
            1203 => {
                manual_mission = "Fast speed to positive direction";
            },

            // Fast speed to negative direction
            1204 => {
                manual_mission = "Fast speed to negative direction";
            },
            _ => {}
        }

        info!("[Shuttle {}] Starting manual mission {} -> {}", shuttle.id ,value, manual_mission)
    }


    // -------------------------------------
    // execute missions
    // -------------------------------------
    fn execute_mission(&self, shuttle: &mut Shuttle) -> ShuttleState{
        // Si hay alguna mision para ejecutar, error y volvemos al estado Ready
        let current_mission= match &shuttle.mission {
            None => {
                warn!("[Shuttle {}] Tried to execute a mission but no mission was found", shuttle.id);
                return ShuttleState::Ready;
            }
            Some(mission) => mission,
        };


        info!("[Shuttle {}] Ejecutando {}", shuttle.id, *current_mission);

        
        match *current_mission {
            ShuttleMission::MoveToFrontOfRack => {
                let shuttle_id = shuttle.id as u32;
                let mut warehouse = self.warehouse.lock().unwrap();
                let fila_almacen = warehouse.rows.get_mut(&shuttle_id).unwrap();
                fila_almacen.move_shuttle(0);  
            },  
            ShuttleMission::Storing => {
                let shuttle_id = shuttle.id as u32;
                let mut warehouse = self.warehouse.lock().unwrap();
                let fila_almacen = warehouse.rows.get_mut(&shuttle_id).unwrap();
                let position = fila_almacen.add_pallet();
                fila_almacen.move_shuttle(position);
            }, 
            _ => warn!("[Shuttle {}] Misión no implementada", shuttle.id),
        }
        
        return ShuttleState::Finish;
    }

    // -------------------------------------
    // utils
    // -------------------------------------
    fn get_mission(mission: u16, options: u16) -> Option<ShuttleMission> {
        match mission {
            // Storing mission
            1 => Some(ShuttleMission::Storing),

            // Retrieving mission
            2 => Some(ShuttleMission::Retrieving),

            // Compacting PUSH
            4 => Some(ShuttleMission::CompactPush),

            // Compacting PULL
            5 => Some(ShuttleMission::CompactPull),

            // Special Function
            6 => {
                match options {
                    // Counting 
                    1 => Some(ShuttleMission::Counting),
                    
                    // Movement front of rack
                    5 => Some(ShuttleMission::MoveToFrontOfRack),

                    // Movement to home positions
                    6 => Some(ShuttleMission::MoveToHome),

                    _ => return None
                }
            },
            _ => return None
        }
    }

    fn get_mission_value( state: &Option<ShuttleMission>) -> u16 {
        if let Some(state) = state {
            match *state {
                ShuttleMission::Storing => 1,
                ShuttleMission::Retrieving => 2,
                ShuttleMission::CompactPush => 4,
                ShuttleMission::CompactPull => 5,
                _ => 6,
            }
        }
        else {
            0
        }
    }
}

impl Service for AutosatService {
    type Request = Request<'static>;
    type Response = Response;
    type Exception = ExceptionCode;
    type Future = future::Ready<Result<Self::Response, Self::Exception>>;

    // Esta funcion se llama por cada request que recibamos de un Cliente
    fn call(&self, req: Self::Request) -> Self::Future {
        let mut shuttle = self.shuttle.lock().unwrap();
        debug!("[Shuttle {}] {req:?}", shuttle.id);

        let result = match req {
            // Lectura sobre registros de SOLO LECTURA
            Request::ReadInputRegisters(addr, cnt ) => {
                shuttle.read_input_registers(addr, cnt)
                    .map(Response::ReadInputRegisters)
            }
            // Lectura sobre registros de LECTURA/ESCRITURA
            Request::ReadHoldingRegisters(addr,cnt ) => {
                shuttle.read_holding_registers(addr, cnt)
                    .map(Response::ReadHoldingRegisters)
            }
            Request::WriteSingleRegister(addr, value) => {
                match self.dispatch_operations(addr, &[value], &mut shuttle) {
                    Ok(()) => Ok(Response::WriteSingleRegister(addr, 1)),
                    Err(e) => Err(e)
                }
            }
            // Escritura de registros de LECTURA/ESCRITURA
            Request::WriteMultipleRegisters(addr, values ) => {
                match self.dispatch_operations(addr, &values, &mut shuttle) {
                    Ok(()) => Ok(Response::WriteMultipleRegisters(addr, values.len() as u16)),
                    Err(e) => Err(e)
                }
            }
            _ => {
                error!("IllegalFunction - Unimplemented function code in request: {req:?}");
                Err(ExceptionCode::IllegalFunction)
            }
        };
        future::ready(result)
    }

}
