use futures::future::{OptionFuture};
use serde::{Deserialize, Serialize};

use crate::{db::model::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow}};

#[derive(Debug, Deserialize)]
pub struct PullRequest {
    pub table_names: Vec<String>,
}

// My little experiment in creating specific implementations for specific generic arguments
// => HOLY cRRap was this experiment NOT little !!! but it paid off eh?
// Basically
//  - This serves as an intermediary from different Futures + Result combos, with each field being Option because 
//          a request may not ask for all fields
//  - That way we can transform from the initial SQL requests (Futures) and their possible errors (Results)
//      and join and return errors all the way to a final result (as shown in the pull handler)
#[derive(Debug, Serialize)]
pub struct PullResponseTemplate<S, RI, LI, LS> {
    pub sessions: Option<S>,
    pub run_infos: Option<RI>,
    pub lift_infos: Option<LI>,
    pub lift_sets: Option<LS>,
}

impl<S, RI, LI, LS, Err> PullResponseTemplate<Result<S, Err>, Result<RI, Err>, Result<LI, Err>, Result<LS, Err>> 
{
    // A lot of errors can happen here, we'll just return the first one spotted
    pub fn pull_first_err(self) -> Result<PullResponseTemplate<S, RI, LI, LS>, Err> {
        Ok(PullResponseTemplate {
            sessions: self.sessions.transpose() ?,
            run_infos: self.run_infos.transpose() ?,
            lift_infos: self.lift_infos.transpose() ?,
            lift_sets: self.lift_sets.transpose() ?,
        })
    }
}

impl<S, RI, LI, LS, FS, FRI, FLI, FLS> PullResponseTemplate<FS, FRI, FLI, FLS>
where
    FS : Future<Output = S>,
    FRI : Future<Output = RI>,
    FLI : Future<Output = LI>,
    FLS : Future<Output = LS>,
{
    // Awaiting on all futures that do (or don't!) exist
    pub async fn join_all(self) -> PullResponseTemplate<S, RI, LI, LS> {
        let (sessions, 
            run_infos, 
            lift_infos, 
            lift_sets) 
            =
            futures::join!(
                OptionFuture::from(self.sessions),
                OptionFuture::from(self.run_infos),
                OptionFuture::from(self.lift_infos),
                OptionFuture::from(self.lift_sets),
            )
            ;

        PullResponseTemplate {
            sessions,
            run_infos,
            lift_infos,
            lift_sets,
        }
    }
}

pub type PullResponse = PullResponseTemplate
    <Vec<SingleSessionPull>, Vec<SingleRunInfoPull>, Vec<SingleLiftInfoPull>, Vec<SingleLiftSetPull>>;

pub type SingleSessionPull = SessionRow;
pub type SingleRunInfoPull = RunInfoRow;
pub type SingleLiftInfoPull = LiftInfoRow;
pub type SingleLiftSetPull = LiftSetRow;