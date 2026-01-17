
use serde::Serialize;
use strum_macros::Display;


#[derive(Debug, Clone, Display, Serialize)]
pub enum ShuttleState {
    Init,
    Ready,
    Working,
    Finish,
    Result,
    FinishACK,
}

#[derive(Debug, Clone, Display, Serialize, PartialEq)]
pub enum ShuttleMission {
    Storing,
    Retrieving,
    CompactPush,
    CompactPull,
    Counting,
    MoveToFrontOfRack,
    MoveToHome
}
