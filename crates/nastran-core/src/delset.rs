//! Port of `vendor/nastran95/mis/delset.f` (`SUBROUTINE DELSET`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE DELSET`.
pub fn delset(ctx: &mut crate::commons::Context) {
    let mut dumtyp: [i32; 9] = [53i32, 54i32, 55i32, 56i32, 57i32, 58i32, 59i32, 60i32, 61i32];
    let mut i: i32 = 0i32;
    let mut izero: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut nc: i32 = 0i32;
    let mut nd: i32 = 0i32;
    let mut ngrids: i32 = 0i32;
    let mut np: i32 = 0i32;
    i = 1;
    let __do_end_17 = 9;
    let __do_step_17 = 1;
    while (__do_step_17 > 0 && i <= __do_end_17) || (__do_step_17 < 0 && i >= __do_end_17) {
        ngrids = ctx.system.get_i32(46 + (((i) - 1))) / 10000000;
        nc = etch_f77_rt::f_mod_i32(ctx.system.get_i32(46 + (((i) - 1))), 10000000) / 10000;
        np = etch_f77_rt::f_mod_i32(ctx.system.get_i32(46 + (((i) - 1))), 10000) / 10;
        // ND IS DECODE AND USED IN ROUTINES DS1 AND DS1A
        nd = etch_f77_rt::f_mod_i32(ctx.system.get_i32(46 + (((i) - 1))), 10);
        izero = (dumtyp[etch_f77_rt::f_idx(i)] - 1)*ctx.gpta1.get_i32(3);
        ctx.gpta1.set_i32(4 + (((izero+6) - 1)), nc + ngrids + 2);
        ctx.gpta1.set_i32(4 + (((izero+9) - 1)), np +2);
        if np == 0 {
            ctx.gpta1.set_i32(4 + (((izero+9) - 1)), 0);
        }
        ctx.gpta1.set_i32(4 + (((izero+10) - 1)), ngrids);
        n = 5*ngrids + 3 + np + nc;
        ctx.gpta1.set_i32(4 + (((izero+12) - 1)), n);
        ctx.gpta1.set_i32(4 + (((izero+15) - 1)), ngrids + 2);
        i += __do_step_17;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn delset_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.gpta1 = etch_f77_rt::WordBuf::new(2048);
            ctx.gpta1.set_i32(1, 61);
            ctx.gpta1.set_i32(2, 100);
            ctx.gpta1.set_i32(3, 16);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(46, 30030011);
            ctx.system.set_i32(47, 40060022);
            ctx.system.set_i32(48, 50090030);
            ctx.system.set_i32(49, 20120041);
            ctx.system.set_i32(50, 30150002);
            ctx.system.set_i32(51, 40180010);
            ctx.system.set_i32(52, 50210021);
            ctx.system.set_i32(53, 20240032);
            ctx.system.set_i32(54, 30270040);
            delset(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.gpta1.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   GPTA1({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.gpta1 = etch_f77_rt::WordBuf::new(2048);
            ctx.gpta1.set_i32(1, 61);
            ctx.gpta1.set_i32(2, 100);
            ctx.gpta1.set_i32(3, 20);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(46, 40030021);
            ctx.system.set_i32(47, 50060032);
            ctx.system.set_i32(48, 20090040);
            ctx.system.set_i32(49, 30120001);
            ctx.system.set_i32(50, 40150012);
            ctx.system.set_i32(51, 50180020);
            ctx.system.set_i32(52, 20210031);
            ctx.system.set_i32(53, 30240042);
            ctx.system.set_i32(54, 40270000);
            delset(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.gpta1.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   GPTA1({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.gpta1 = etch_f77_rt::WordBuf::new(2048);
            ctx.gpta1.set_i32(1, 61);
            ctx.gpta1.set_i32(2, 100);
            ctx.gpta1.set_i32(3, 24);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(46, 50030031);
            ctx.system.set_i32(47, 20060042);
            ctx.system.set_i32(48, 30090000);
            ctx.system.set_i32(49, 40120011);
            ctx.system.set_i32(50, 50150022);
            ctx.system.set_i32(51, 20180030);
            ctx.system.set_i32(52, 30210041);
            ctx.system.set_i32(53, 40240002);
            ctx.system.set_i32(54, 50270010);
            delset(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.gpta1.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   GPTA1({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/delset.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
