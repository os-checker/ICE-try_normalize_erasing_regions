#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_interface;
extern crate rustc_middle;
extern crate rustc_public;

fn main() {
    let rustc_args: Vec<_> = std::env::args().collect();
    _ = rustc_public::run!(&rustc_args, || {
        run();
        ControlFlow::Break::<(), ()>(())
    });
}

fn run() {
    for fn_def in rustc_public::local_crate().fn_defs() {
        if let Some(body) = fn_def.body() {
            dbg!(fn_def.name());
            let mut collector = Collector::default();
            collector.visit_body(&body);
            dbg!(collector.v_instance());
        }
    }
}

use rustc_public::{
    CrateDef,
    mir::{MirVisitor, mono::Instance, visit::Location},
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
    fn v_instance(&self) -> Vec<Instance> {
        let mut v = Vec::<Instance>::new();
        for ty in &self.v_ty {
            if let RigidTy::FnDef(fn_def, ref args) = ty.ty
                && let Ok(instance) = Instance::resolve(fn_def, args)
            {
                v.push(instance);
            }
        }
        v
    }
}
