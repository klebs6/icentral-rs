// ---------------- [ File: icentral-alg/src/lib.rs ]
//! Incremental betweenness centrality and the `icentral` command.
//!
//! Run `icentral <graph-file> <scores-file> [worker-count]` with a positive
//! worker count. By default the process uses the available parallelism.
//! The input starts with the vertex and edge counts, then one zero-based
//! endpoint pair per edge. Whitespace separates numbers. The output has one
//! `vertex: score` line per vertex, including isolates. See [run_parallel_brandes].
//!
//! The optional `mpi` feature builds the separate `kdd_mpi` example.
//! Every rank needs the same input files. The example partitions edits among
//! ranks and checks graph and block deltas when both modes are selected.
#[macro_use] pub mod imports; use imports::*;

#[cfg(feature = "mpi")]
pub use mpi::{
    ffi::{MPI_Status,MPI_Send,RSMPI_UINT8_T,RSMPI_COMM_WORLD,MPI_ANY_TAG},
    traits::{Destination,Communicator},
    collective::CommunicatorCollectives,
};

x!{do_paper_exp}
x!{do_paper_exp_inc_brandes}
x!{do_paper_exp_inc_qube}
x!{fill_path_vec}
x!{icentral_alg}
x!{icentral_block}
x!{icentral_iter}
#[cfg(feature = "mpi")]
x!{kdd_exp_main}
x!{paper_exp_main}
x!{run_parallel_brandes}
