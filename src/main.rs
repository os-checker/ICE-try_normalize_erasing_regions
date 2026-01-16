#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_public;

fn main() {
    let rustc_args: Vec<_> = std::env::args().collect();
    _ = rustc_public::run_with_tcx!(&rustc_args, |tcx| {
        run(tcx);
        ControlFlow::Break::<(), ()>(())
    });
}

fn run(tcx: TyCtxt) {
    for fn_def in rustc_public::local_crate().fn_defs() {
        if let Some(body) = fn_def.body() {
            dbg!(fn_def.name());
            let mut collector = Collector::default();
            collector.visit_body(&body);
            dbg!(collector.v_instance(tcx));
        }
    }
}

use rustc_middle::ty::Instance;
// use rustc_public::mir::mono::Instance;

use rustc_middle::ty::{TyCtxt, TypingEnv};
use rustc_public::{
    CrateDef,
    mir::{MirVisitor, visit::Location},
    rustc_internal::{internal, stable},
    ty::{RigidTy, Span, Ty, TyKind},
};

pub struct Type {
    pub ty: RigidTy,
    pub span: Span,
}

#[derive(Default)]
pub struct Collector {
    v_ty: Vec<Type>,
}

impl MirVisitor for Collector {
    fn visit_ty(&mut self, ty: &Ty, location: Location) {
        if let TyKind::RigidTy(ty) = ty.kind() {
            self.v_ty.push(Type {
                ty,
                span: location.span(),
            });
        }
        self.super_ty(ty);
    }
}

impl Collector {
    fn v_instance<'tcx>(&self, tcx: TyCtxt<'tcx>) -> Vec<Instance<'tcx>> {
        let mut v = Vec::<Instance>::new();
        let typing_env = TypingEnv::fully_monomorphized().with_post_analysis_normalized(tcx);
        for ty in &self.v_ty {
            if let RigidTy::FnDef(fn_def, args) = &ty.ty
            // && let Ok(instance) = Instance::resolve(fn_def, args) // ICE
            {
                let ty = (fn_def, args);
                eprintln!("Getting {ty:?}");
                let def_id = internal(tcx, fn_def.def_id());
                let args = internal(tcx, args);
                // if let Ok(args) = tcx.try_normalize_erasing_regions(typing_env, args) { // NO ICE
                match Instance::try_resolve(tcx, typing_env, def_id, args) {
                    // ICE
                    Ok(Some(instance)) => v.push(instance),
                    Ok(None) => eprintln!("No instance for {ty:?}"),
                    Err(err) => eprintln!("Failed to resolve instance for {ty:?}: {err:?}"),
                }
                // } else {
                //     let instance = Instance::new_raw(def_id, args); // NO ICE
                //     // eprintln!("stable: {:?}", stable(instance)); // ICE
                //     v.push(instance);
                // }
            }
        }
        v
    }
}
