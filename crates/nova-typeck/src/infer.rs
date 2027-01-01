//! The unification engine: inference variables, occurs check, substitution.

use nova_hir::Ty;

/// Inference context: a table of type variables and their solutions.
///
/// Uses plain substitution (Robinson unification) — variable count per
/// function body is small at this stage, so no union-find is needed yet.
#[derive(Debug, Default)]
pub struct InferCtx {
    vars: Vec<Option<Ty>>,
    /// The variables `Never` met while they were unsolved, which
    /// [`InferCtx::settle_never`] reads.
    met_never: Vec<u32>,
}

impl InferCtx {
    /// Allocate a fresh, unsolved inference variable.
    pub fn fresh(&mut self) -> Ty {
        let id = self.vars.len() as u32;
        self.vars.push(None);
        Ty::Var(id)
    }

    /// Follow variable bindings one level at a time until reaching a
    /// non-variable type or an unsolved variable.
    pub fn shallow_resolve(&self, ty: &Ty) -> Ty {
        let mut ty = ty.clone();
        while let Ty::Var(v) = ty {
            match &self.vars[v as usize] {
                Some(t) => ty = t.clone(),
                None => return Ty::Var(v),
            }
        }
        ty
    }

    /// Deeply apply the current substitution to a type.
    pub fn apply(&self, ty: &Ty) -> Ty {
        match self.shallow_resolve(ty) {
            Ty::Fn { params, ret } => Ty::Fn {
                params: params.iter().map(|p| self.apply(p)).collect(),
                ret: Box::new(self.apply(&ret)),
            },
            Ty::Sum { def_id, args } => Ty::Sum {
                def_id,
                args: args.iter().map(|a| self.apply(a)).collect(),
            },
            Ty::Record { def_id, args } => Ty::Record {
                def_id,
                args: args.iter().map(|a| self.apply(a)).collect(),
            },
            Ty::Array(elem) => Ty::Array(Box::new(self.apply(&elem))),
            Ty::Tuple(elems) => Ty::Tuple(elems.iter().map(|e| self.apply(e)).collect()),
            Ty::Future(out) => Ty::Future(Box::new(self.apply(&out))),
            Ty::Assoc { on, assoc } => Ty::Assoc {
                on: Box::new(self.apply(&on)),
                assoc,
            },
            other => other,
        }
    }

    /// Occurs check: does variable `v` appear in `ty` (after resolution)?
    fn occurs(&self, v: u32, ty: &Ty) -> bool {
        match self.shallow_resolve(ty) {
            Ty::Var(w) => v == w,
            Ty::Fn { params, ret } => {
                params.iter().any(|p| self.occurs(v, p)) || self.occurs(v, &ret)
            }
            Ty::Sum { args, .. } | Ty::Record { args, .. } => {
                args.iter().any(|a| self.occurs(v, a))
            }
            Ty::Array(elem) => self.occurs(v, &elem),
            Ty::Tuple(elems) => elems.iter().any(|e| self.occurs(v, e)),
            Ty::Future(out) => self.occurs(v, &out),
            Ty::Assoc { on, .. } => self.occurs(v, &on),
            _ => false,
        }
    }

    /// Unify two types. Returns `false` on mismatch (the caller reports the
    /// diagnostic — it has the spans and the name table).
    ///
    /// `Never` unifies with anything (it is the bottom type), and `Error`
    /// unifies with anything to suppress cascading diagnostics.
    ///
    /// **`Never` binds no variable** (6.7c0, ADR 0073). What never returns
    /// says nothing of the type of the place it stands in: bound to it, `o`
    /// in `o = Some(panic("x"))` was an `Option<!>` that took `Some(5)` too,
    /// and whatever read the 5 was compiled as code that is never reached.
    /// The variable is remembered instead, for [`InferCtx::settle_never`].
    /// So no variable ever holds `Never`, and no type built here may hold it
    /// inside: see [`InferCtx::part`].
    pub fn unify(&mut self, a: &Ty, b: &Ty) -> bool {
        let a = self.shallow_resolve(a);
        let b = self.shallow_resolve(b);
        match (&a, &b) {
            (Ty::Var(v), Ty::Never) | (Ty::Never, Ty::Var(v)) => {
                self.met_never.push(*v);
                true
            }
            (Ty::Var(v), _) => {
                if let Ty::Var(w) = b {
                    if *v == w {
                        return true;
                    }
                }
                if self.occurs(*v, &b) {
                    return false;
                }
                self.vars[*v as usize] = Some(b);
                true
            }
            (_, Ty::Var(w)) => {
                if self.occurs(*w, &a) {
                    return false;
                }
                self.vars[*w as usize] = Some(a);
                true
            }
            (Ty::Error, _) | (_, Ty::Error) => true,
            (Ty::Never, _) | (_, Ty::Never) => true,
            (Ty::Int, Ty::Int)
            | (Ty::Float, Ty::Float)
            | (Ty::Bool, Ty::Bool)
            | (Ty::Char, Ty::Char)
            | (Ty::String, Ty::String)
            | (Ty::Bytes, Ty::Bytes)
            | (Ty::Unit, Ty::Unit) => true,
            (Ty::Param(i), Ty::Param(j)) => i == j,
            (
                Ty::Fn {
                    params: p1,
                    ret: r1,
                },
                Ty::Fn {
                    params: p2,
                    ret: r2,
                },
            ) => {
                p1.len() == p2.len()
                    && p1
                        .clone()
                        .iter()
                        .zip(p2.clone().iter())
                        .all(|(x, y)| self.unify(x, y))
                    && self.unify(&r1.clone(), &r2.clone())
            }
            (
                Ty::Sum {
                    def_id: d1,
                    args: a1,
                },
                Ty::Sum {
                    def_id: d2,
                    args: a2,
                },
            )
            | (
                Ty::Record {
                    def_id: d1,
                    args: a1,
                },
                Ty::Record {
                    def_id: d2,
                    args: a2,
                },
            ) => {
                d1 == d2
                    && a1.len() == a2.len()
                    && a1
                        .clone()
                        .iter()
                        .zip(a2.clone().iter())
                        .all(|(x, y)| self.unify(x, y))
            }
            (Ty::Array(e1), Ty::Array(e2)) => self.unify(&e1.clone(), &e2.clone()),
            (Ty::Tuple(t1), Ty::Tuple(t2)) => {
                t1.len() == t2.len()
                    && t1
                        .clone()
                        .iter()
                        .zip(t2.clone().iter())
                        .all(|(x, y)| self.unify(x, y))
            }
            (Ty::Future(o1), Ty::Future(o2)) => self.unify(&o1.clone(), &o2.clone()),
            (Ty::Assoc { on: o1, assoc: a1 }, Ty::Assoc { on: o2, assoc: a2 }) => {
                a1 == a2 && self.unify(&o1.clone(), &o2.clone())
            }
            _ => false,
        }
    }

    /// `ty`, an expression's type, as a part of a larger one: an element's of
    /// a tuple or an array, or a parameter's of a function. `Never` there is
    /// a fresh variable that `Never` met, so that `(panic("x"), 1)` is a
    /// `(?0, Int)` that a later `(7, 8)` makes a `(Int, Int)`: `unify`
    /// passes over a `Never` inside a type, and the type would keep it.
    pub fn part(&mut self, ty: &Ty) -> Ty {
        if self.shallow_resolve(ty) != Ty::Never {
            return ty.clone();
        }
        let var = self.fresh();
        self.unify(&var, &Ty::Never);
        var
    }

    /// Bind each variable that is still unsolved, and that `Never` met, to
    /// `Never`: once a function, after all of its unification and before its
    /// types are read for the last time. A variable `Never` met and that was
    /// then bound to another unsolved one settles that one, so the memory
    /// needs no care when two variables become one; and one bound to a type,
    /// as a pattern's `Some(w)` makes it an `Option<?1>`, settles what is
    /// unsolved in that.
    ///
    /// No value ever came to such a variable's type, or the value's own type
    /// would have solved it, so an expression of that type cannot return.
    pub fn settle_never(&mut self) {
        let met = std::mem::take(&mut self.met_never);
        for v in 0..self.vars.len() as u32 {
            if self.vars[v as usize].is_none() && met.iter().any(|m| self.occurs(v, &Ty::Var(*m))) {
                self.vars[v as usize] = Some(Ty::Never);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unify_var_binds() {
        let mut cx = InferCtx::default();
        let v = cx.fresh();
        assert!(cx.unify(&v, &Ty::Int));
        assert_eq!(cx.apply(&v), Ty::Int);
    }

    #[test]
    fn unify_mismatch_fails() {
        let mut cx = InferCtx::default();
        assert!(!cx.unify(&Ty::Int, &Ty::String));
    }

    #[test]
    fn occurs_check_rejects_infinite_type() {
        let mut cx = InferCtx::default();
        let v = cx.fresh();
        let f = Ty::Fn {
            params: vec![v.clone()],
            ret: Box::new(Ty::Unit),
        };
        assert!(!cx.unify(&v, &f));
    }

    #[test]
    fn never_unifies_with_anything() {
        let mut cx = InferCtx::default();
        assert!(cx.unify(&Ty::Never, &Ty::Int));
        assert!(cx.unify(&Ty::String, &Ty::Never));
    }

    // `Never` binds nothing, on either side: the value that comes next does.
    #[test]
    fn never_leaves_a_variable_to_the_next_value() {
        let mut cx = InferCtx::default();
        let (v, w) = (cx.fresh(), cx.fresh());
        assert!(cx.unify(&v, &Ty::Never));
        assert!(cx.unify(&Ty::Never, &w));
        assert_eq!(cx.apply(&v), v);
        assert!(cx.unify(&v, &Ty::Int));
        assert!(cx.unify(&Ty::String, &w));
        cx.settle_never();
        assert_eq!(cx.apply(&v), Ty::Int);
        assert_eq!(cx.apply(&w), Ty::String);
    }

    // One that nothing else solves is `Never` once settled, whichever of two
    // variables made one met it, and whether before or after; one that never
    // met it stays unsolved.
    #[test]
    fn a_variable_only_never_met_settles_to_never() {
        for (first, swap, late) in [
            (true, false, false),
            (true, true, false),
            (false, false, false),
            (false, true, false),
            (true, false, true),
            (false, false, true),
        ] {
            let mut cx = InferCtx::default();
            let (v, w, other) = (cx.fresh(), cx.fresh(), cx.fresh());
            let met = if first { &v } else { &w };
            if !late {
                assert!(cx.unify(met, &Ty::Never));
            }
            assert!(if swap {
                cx.unify(&w, &v)
            } else {
                cx.unify(&v, &w)
            });
            if late {
                assert!(cx.unify(met, &Ty::Never));
            }
            cx.settle_never();
            assert_eq!(cx.apply(&v), Ty::Never, "{first} {swap} {late}");
            assert_eq!(cx.apply(&w), Ty::Never, "{first} {swap} {late}");
            assert_eq!(cx.apply(&other), other);
        }
    }

    // A part of a larger type that never returns is a variable, solved by
    // the part that stands in its place later; any other part is itself.
    #[test]
    fn never_as_a_part_is_a_variable() {
        let mut cx = InferCtx::default();
        let known = cx.fresh();
        assert!(cx.unify(&known, &Ty::Bool));
        assert_eq!(cx.part(&Ty::Int), Ty::Int);
        assert_eq!(cx.part(&known), known);
        let pair = Ty::Tuple(vec![cx.part(&Ty::Never), cx.part(&Ty::Never)]);
        assert!(cx.unify(&pair, &Ty::Tuple(vec![Ty::Int, Ty::Never])));
        cx.settle_never();
        assert_eq!(cx.apply(&pair), Ty::Tuple(vec![Ty::Int, Ty::Never]));
    }

    // So is each unsolved part of what one it met was solved to; a part that
    // was solved keeps its type, and what is no part of it is left.
    #[test]
    fn settling_reaches_the_parts_of_what_never_met() {
        let mut cx = InferCtx::default();
        let (v, a, b, other) = (cx.fresh(), cx.fresh(), cx.fresh(), cx.fresh());
        assert!(cx.unify(&v, &Ty::Never));
        let f = Ty::Fn {
            params: vec![a.clone(), Ty::Array(Box::new(b.clone()))],
            ret: Box::new(Ty::Tuple(vec![Ty::Int, a.clone()])),
        };
        assert!(cx.unify(&v, &f));
        assert!(cx.unify(&b, &Ty::Bool));
        cx.settle_never();
        assert_eq!(cx.apply(&a), Ty::Never);
        assert_eq!(cx.apply(&b), Ty::Bool);
        assert_eq!(cx.apply(&other), other);
        assert!(!cx.apply(&v).has_vars());
    }

    #[test]
    fn fn_types_unify_structurally() {
        let mut cx = InferCtx::default();
        let v = cx.fresh();
        let a = Ty::Fn {
            params: vec![Ty::Int],
            ret: Box::new(v.clone()),
        };
        let b = Ty::Fn {
            params: vec![Ty::Int],
            ret: Box::new(Ty::Bool),
        };
        assert!(cx.unify(&a, &b));
        assert_eq!(cx.apply(&v), Ty::Bool);
    }

    // A projection is opaque to the unifier: two projections match only when
    // they name the same associated type on unifiable Self types. Anything
    // else must already have been normalized away by the caller, which is why
    // there is no Assoc-vs-concrete arm.
    #[test]
    fn assoc_unifies_only_with_the_same_projection() {
        use nova_resolver::DefId;
        let item = DefId(7);
        let other = DefId(8);
        let mut icx = InferCtx::default();
        let a = Ty::Assoc {
            on: Box::new(Ty::Int),
            assoc: item,
        };
        let b = Ty::Assoc {
            on: Box::new(Ty::Int),
            assoc: item,
        };
        assert!(icx.unify(&a, &b), "same projection on same Self");

        let c = Ty::Assoc {
            on: Box::new(Ty::Bool),
            assoc: item,
        };
        assert!(!icx.unify(&a, &c), "same name, different Self");

        let d = Ty::Assoc {
            on: Box::new(Ty::Int),
            assoc: other,
        };
        assert!(!icx.unify(&a, &d), "different associated type");

        assert!(!icx.unify(&a, &Ty::Int), "a projection is not Int");
    }

    // The Self type is an ordinary type position, so a variable inside it must
    // solve through unification like any other.
    #[test]
    fn assoc_unification_solves_a_var_inside_the_self_type() {
        use nova_resolver::DefId;
        let item = DefId(7);
        let mut icx = InferCtx::default();
        let v = icx.fresh();
        let a = Ty::Assoc {
            on: Box::new(v.clone()),
            assoc: item,
        };
        let b = Ty::Assoc {
            on: Box::new(Ty::Int),
            assoc: item,
        };
        assert!(icx.unify(&a, &b));
        assert_eq!(icx.apply(&v), Ty::Int);
    }

    // occurs must see through a projection, or `?0 == ?0::Item` would bind a
    // variable to a type containing itself and `apply` would not terminate.
    #[test]
    fn occurs_looks_inside_a_projection() {
        use nova_resolver::DefId;
        let mut icx = InferCtx::default();
        let v = icx.fresh();
        let proj = Ty::Assoc {
            on: Box::new(v.clone()),
            assoc: DefId(7),
        };
        assert!(
            !icx.unify(&v, &proj),
            "occurs check must reject ?0 = ?0::Item"
        );
    }

    // occurs must not flag a projection whose Self type has nothing to do
    // with the variable — only recursing into `on` and actually finding the
    // variable there should reject the unification. (A mutant that ignores
    // `on` and always reports "found" would make this spuriously fail and
    // reject an otherwise-valid unification.)
    #[test]
    fn occurs_does_not_reject_a_var_unrelated_to_the_projections_self_type() {
        use nova_resolver::DefId;
        let mut icx = InferCtx::default();
        let v = icx.fresh();
        let proj = Ty::Assoc {
            on: Box::new(Ty::Int),
            assoc: DefId(7),
        };
        assert!(
            icx.unify(&v, &proj),
            "v does not occur in `proj`'s Self type, so unification must succeed"
        );
        assert_eq!(icx.apply(&v), proj);
    }

    // `apply` backs `display_ty` (via `show`), so a broken Assoc arm would
    // render a stale unresolved variable inside every diagnostic that
    // mentions a projection. Exercise `apply` on a value that is itself
    // `Ty::Assoc` at the top level, not just on the bare `Var` that resolves
    // to one (as `assoc_unification_solves_a_var_inside_the_self_type` does).
    #[test]
    fn apply_resolves_a_solved_var_inside_a_top_level_projection() {
        use nova_resolver::DefId;
        let mut icx = InferCtx::default();
        let v = icx.fresh();
        assert!(icx.unify(&v, &Ty::Int));
        let proj = Ty::Assoc {
            on: Box::new(v.clone()),
            assoc: DefId(7),
        };
        let resolved = icx.apply(&proj);
        assert_eq!(
            resolved,
            Ty::Assoc {
                on: Box::new(Ty::Int),
                assoc: DefId(7),
            },
            "apply must resolve the solved var inside `on`, not just pass the projection through"
        );
    }

    // --- `Ty::Tuple` (5.0 spec §4.1) ---

    #[test]
    fn unify_solves_vars_inside_tuples_element_by_element() {
        let mut cx = InferCtx::default();
        let a = cx.fresh();
        let b = cx.fresh();
        let pat = Ty::Tuple(vec![a.clone(), Ty::Tuple(vec![b.clone()])]);
        let ground = Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::String])]);
        assert!(cx.unify(&pat, &ground));
        assert_eq!(cx.apply(&pat), ground);
    }

    #[test]
    fn tuples_of_different_arity_or_elements_do_not_unify() {
        let mut cx = InferCtx::default();
        let two = Ty::Tuple(vec![Ty::Int, Ty::Int]);
        assert!(!cx.unify(&two, &Ty::Tuple(vec![Ty::Int, Ty::Int, Ty::Int])));
        assert!(!cx.unify(&two, &Ty::Tuple(vec![Ty::Int, Ty::Bool])));
        // A tuple of one is not its element.
        assert!(!cx.unify(&Ty::Tuple(vec![Ty::Int]), &Ty::Int));
        assert!(!cx.unify(&two, &Ty::Unit));
    }

    #[test]
    fn occurs_check_reaches_inside_a_tuple() {
        let mut cx = InferCtx::default();
        let v = cx.fresh();
        assert!(!cx.unify(&v, &Ty::Tuple(vec![Ty::Int, v.clone()])));
    }
}
