//! Run with mpirun and a shared KDD configuration file.
//! Four header lines precede whitespace-separated graph paths.
//! 1. Deletion flag (0 for insertion)
//! 2. Edit count, worker count, seed
//! 3. External edges flag, graph flag, BCC flag
//! 4. 0,0,0,0 (the legacy baselines are separate experiments)
//! External files use the graph path plus .edges, one existing pair per line.
use icentral_alg::{kdd_exp_main, Communicator};
use icentral_graph_hash::GraphHash;

fn main() -> Result<(), String> {
    let (universe, _) = mpi::initialize_with_threading(mpi::Threading::Funneled)
        .ok_or_else(|| "MPI is already initialized".to_owned())?;
    let world = universe.world();
    kdd_exp_main::<GraphHash>(world.rank(), world.size(), &world)
        .map_err(|error| format!("{error:?}"))
}
