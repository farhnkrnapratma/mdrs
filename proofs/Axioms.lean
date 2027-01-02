import Mdrs

-- CI compares this output with axioms.expected: a `sorry` would add `sorryAx`.
#print axioms mdrs.kernel.url.url_scheme_allowed_spec
#print axioms mdrs.kernel.url.rejects_dangerous
#print axioms mdrs.kernel.slug.id_bytes_spec
#print axioms mdrs.kernel.slug.id_bytes_safe
#print axioms mdrs.kernel.slug.id_bytes_idem
