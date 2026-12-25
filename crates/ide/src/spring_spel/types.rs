use base_db::Db;
use hir::Ty;

pub(super) fn indexed_type(db: &dyn Db, ty: &Ty) -> Option<Ty> {
    if let Ty::Array(element) = ty {
        return Some((**element).clone());
    }
    for super_ty in hir::all_super_tys(db, ty) {
        let Ty::Class(class, args) = super_ty else {
            continue;
        };
        let index = match class.binary_name(db).as_str() {
            "java/util/Map" => 1,
            "java/util/Collection" => 0,
            "java/lang/String" => return Some(Ty::well_known(db, "java/lang/String")),
            _ => continue,
        };
        return Some(
            args.get(index)
                .map_or_else(|| Ty::object(db), |arg| arg.upper_bound(db)),
        );
    }
    None
}

pub(super) fn accepts_arguments(db: &dyn Db, params: &[Ty], args: &[Ty], varargs: bool) -> bool {
    let fixed = params.len().saturating_sub(usize::from(varargs));
    if args.len() < fixed || (!varargs && args.len() != fixed) {
        return false;
    }
    args.iter().enumerate().all(|(index, arg)| {
        if index < fixed {
            return hir::is_assignable(db, arg, &params[index]);
        }
        let Some(Ty::Array(element)) = params.last() else {
            return false;
        };
        hir::is_assignable(db, arg, element)
            || (args.len() == params.len() && hir::is_assignable(db, arg, &params[index]))
    })
}
