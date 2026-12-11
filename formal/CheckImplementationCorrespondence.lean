/- CP14.2 verification entry point. Compile after CanonicalImplementationCorrespondence.lean. -/
import CanonicalImplementationCorrespondence

#check @BQS.CP14.Impl.leaf_rt
#check @BQS.CP14.Impl.leafRT_admitted
#check @BQS.CP14.Impl.rustPost_imp_specPost
#check @BQS.CP14.Impl.specSig_of_post_imp
#check @BQS.CP14.Impl.L_COV_rust_model
#check @BQS.CP14.Impl.emsg_wobj_projection_or_ctx_collision
#check @BQS.CP14.Impl.L_COV_global_signed
#check @BQS.CP14.Impl.esig_global_imp_perkey
#check @BQS.CP14.Impl.emsg_perkey_imp_global
#check @BQS.CP14.Impl.rust_alg_rt
#check @BQS.CP14.Impl.rust_pk_len_byte
#check @BQS.CP14.Impl.rust_leaf_rt
#check @BQS.CP14.Impl.L_COV_rust_codec

#print axioms BQS.CP14.Impl.leaf_rt
#print axioms BQS.CP14.Impl.leafRT_admitted
#print axioms BQS.CP14.Impl.rustPost_imp_specPost
#print axioms BQS.CP14.Impl.specSig_of_post_imp
#print axioms BQS.CP14.Impl.L_COV_rust_model
#print axioms BQS.CP14.Impl.emsg_wobj_projection_or_ctx_collision
#print axioms BQS.CP14.Impl.L_COV_global_signed
#print axioms BQS.CP14.Impl.esig_global_imp_perkey
#print axioms BQS.CP14.Impl.emsg_perkey_imp_global
#print axioms BQS.CP14.Impl.rust_alg_rt
#print axioms BQS.CP14.Impl.rust_pk_len_byte
#print axioms BQS.CP14.Impl.rust_leaf_rt
#print axioms BQS.CP14.Impl.L_COV_rust_codec
