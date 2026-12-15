// ---------------- [ File: icentral-graph/src/init_bc.rs ]
crate::ix!();

impl<GH> InitBetweennessCentrality for Graph<GH> 
where GH: GetLimitedNodeIdRange,
      Self: GetLimitedNodeIdRange
{
    fn init_bc(&mut self) 
    -> Result<(),BetweennessCentralityError>  
    {
        if !self.bc_computed {

            self.scores = brandes_bc(self,None)?;

            self.bc_computed = true;
        }

        Ok(())
    }
}
