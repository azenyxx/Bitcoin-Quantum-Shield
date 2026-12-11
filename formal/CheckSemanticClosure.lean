/- CP14.1 verification entry point. Compile after CanonicalSemanticClosure.lean. -/
import CanonicalSemanticClosure

#check @BQS.CP14.Closure.specSig_closed
#check @BQS.CP14.Closure.mkLeaf_injective
#check @BQS.CP14.Closure.hoKey_closed
#check @BQS.CP14.Closure.emsg_wobj_forces_distinct_tx
#check @BQS.CP14.Closure.emsg_wdef_forces_distinct_tuple
#check @BQS.CP14.Closure.L_COV_semantic_closure
#check @BQS.CP14.Closure.L_COV_WObj_refined
#check @BQS.CP14.Closure.leafRT_satisfiable

#print axioms BQS.CP14.Closure.specSig_closed
#print axioms BQS.CP14.Closure.mkLeaf_injective
#print axioms BQS.CP14.Closure.hoKey_closed
#print axioms BQS.CP14.Closure.emsg_wobj_forces_distinct_tx
#print axioms BQS.CP14.Closure.emsg_wdef_forces_distinct_tuple
#print axioms BQS.CP14.Closure.L_COV_semantic_closure
#print axioms BQS.CP14.Closure.L_COV_WObj_refined
#print axioms BQS.CP14.Closure.leafRT_satisfiable
