//! Port of `vendor/nastran95/mis/timeeq.f` (`SUBROUTINE TIMEEQ`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn timeeq_impl(__entry: i32, ctx: &mut crate::commons::Context, b: f32, bbar: f32, c: f32, cbar: f32, r: f32, ientry: i32, ncol: i32, tim: &mut f32, ab: f32, abbar: f32, ac: f32, acbar: f32, ar: f32, jentry: i32, ancol: f32, timex: &mut f32, ib: i32, ibbar: i32, ic: i32, icbar: i32, incol: i32, kentry: i32, nx: i32, ir: &mut i32) {
    let mut aio: f32 = 0.0f32;
    let mut amb: f32 = 0.0f32;
    let mut amc: f32 = 0.0f32;
    let mut apak: f32 = 0.0f32;
    let mut ientr: i32 = 0i32;
    let mut iret: i32 = 0i32;
    let mut k1: f32 = 0.0f32;
    let mut k10: i32 = 0i32;
    let mut k2: f32 = 0.0f32;
    let mut k3: f32 = 0.0f32;
    let mut k4: f32 = 0.0f32;
    let mut k5: f32 = 0.0f32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                iret = 0;
                ientr = ientry;
                __label = 1;
            }
            1 => {
                amb = ctx.ntime.get_f32(9 + (((ctx.system.get_i32(55)) - 1)));
                amc = ctx.ntime.get_f32(13 + (((ctx.system.get_i32(55)) - 1)));
                if ctx.system.get_i32(40) < 60 {
                    __label = 2;
                    continue 'dispatch;
                }
                amb = 3.0_f32*amb;
                amc = 3.0_f32*amc;
                __label = 2;
            }
            2 => {
                aio = ctx.ntime.get_f32(2);
                apak = ctx.ntime.get_f32(3);
                if ientr == 1 {
                    __label = 10;
                    continue 'dispatch;
                }
                amb = 5.0_f32*amb;
                amc = 5.0_f32*amc;
                aio = aio+aio;
                apak = 1.1_f32*apak;
                __label = 10;
            }
            10 => {
                if iret == 1 {
                    __label = 20;
                    continue 'dispatch;
                }
                (*tim) = ((ncol) as f32)*(amb*bbar*r+amc*(bbar*c+bbar*cbar+b*cbar+ 2.0_f32*c*cbar)+aio*bbar*(b+bbar-r-1.0_f32))*1.0e-06_f32;
                return;
            }
            3000000 => {
                // ====================================================
                iret = 1;
                ientr = jentry;
                __label = 1;
                continue 'dispatch;
            }
            20 => {
                (*timex) = 0.0_f32;
                k1 = ancol - ab - abbar - abbar;
                if k1 <= 0.0 {
                    __label = 30;
                    continue 'dispatch;
                }
                (*timex) = k1*(amb*abbar*ar+aio*abbar*(ab+abbar-ar)+apak*(ab+abbar* 2.0_f32));
                __label = 30;
            }
            30 => {
                k2 = ab + abbar;
                k3 = k2;
                if ancol >= ab+abbar+abbar {
                    __label = 35;
                    continue 'dispatch;
                }
                k2 = ancol - abbar;
                k3 = ab + abbar;
                if ancol < ab+abbar {
                    k3 = ancol;
                }
                __label = 35;
            }
            35 => {
                (*timex) = (*timex)+0.5_f32*k2*(abbar*k2*amb+(k3-ar)*(aio-amb)*abbar+ 2.0_f32*apak*abbar+apak*k2);
                if ancol < ab+abbar+abbar {
                    __label = 40;
                    continue 'dispatch;
                }
                k4 = ab + abbar - ar;
                k5 = ab + 1.5_f32*abbar;
                if ab > ar {
                    k4 = abbar;
                }
                __label = 50;
                continue 'dispatch;
            }
            40 => {
                k4 = ancol - ar;
                k5 = ancol;
                if ancol-ar > abbar {
                    k4 = abbar;
                }
                __label = 50;
            }
            50 => {
                (*timex) = (*timex)+(abbar).powi(3)/3.0_f32*amb+(k4).powi(3)*0.5_f32*aio+apak*abbar*k5;
                (*timex) = ((*timex)+(ancol-abbar)*(amc*(abbar*ac+ab*acbar+abbar*acbar+ ac*acbar)+apak*(ac+acbar)))*1.0e-06_f32;
                return;
            }
            3000001 => {
                // ==================================================
                // ENTRY FOR THE CORE FUNCTION
                (*ir) = (nx-((ib+ibbar+1) +2*kentry*i32::min(incol, ib+ibbar+ibbar)+ 2*kentry*ic*(ibbar+2)+2*icbar*kentry*(i32::min(ib+ibbar, incol)+1) +2*kentry*ic*icbar +ic+icbar*kentry+icbar)-6*ctx.system.get_i32(1))/ (2*kentry*ibbar);
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE TIMEEQ`.
pub fn timeeq(ctx: &mut crate::commons::Context, b: f32, bbar: f32, c: f32, cbar: f32, r: f32, ientry: i32, ncol: i32, tim: &mut f32) {
    let mut _unused_timex: f32 = 0.0f32;
    let mut _unused_ir: i32 = 0i32;
    timeeq_impl(0, ctx, b, bbar, c, cbar, r, ientry, ncol, tim, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0i32, 0.0f32, &mut _unused_timex, 0i32, 0i32, 0i32, 0i32, 0i32, 0i32, 0i32, &mut _unused_ir)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY TFIN` (inside `TIMEEQ`).
pub fn tfin(ctx: &mut crate::commons::Context, ab: f32, abbar: f32, ac: f32, acbar: f32, ar: f32, jentry: i32, ancol: f32, timex: &mut f32) {
    let mut _unused_tim: f32 = 0.0f32;
    let mut _unused_ir: i32 = 0i32;
    timeeq_impl(3000000, ctx, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0i32, 0i32, &mut _unused_tim, ab, abbar, ac, acbar, ar, jentry, ancol, timex, 0i32, 0i32, 0i32, 0i32, 0i32, 0i32, 0i32, &mut _unused_ir)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY RCORE` (inside `TIMEEQ`).
pub fn rcore(ctx: &mut crate::commons::Context, ib: i32, ibbar: i32, ic: i32, icbar: i32, incol: i32, kentry: i32, nx: i32, ir: &mut i32) {
    let mut _unused_tim: f32 = 0.0f32;
    let mut _unused_timex: f32 = 0.0f32;
    timeeq_impl(3000001, ctx, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0i32, 0i32, &mut _unused_tim, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0i32, 0.0f32, &mut _unused_timex, ib, ibbar, ic, icbar, incol, kentry, nx, ir)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn timeeq_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ntime = etch_f77_rt::WordBuf::new(2048);
            ctx.ntime.set_i32(1, 2);
            ctx.ntime.set_i32(2, 3);
            ctx.ntime.set_i32(3, 4);
            ctx.ntime.set_i32(4, 1);
            ctx.ntime.set_i32(5, 2);
            ctx.ntime.set_i32(6, 3);
            ctx.ntime.set_i32(7, 4);
            ctx.ntime.set_i32(8, 1);
            ctx.ntime.set_i32(9, 2);
            ctx.ntime.set_i32(10, 3);
            ctx.ntime.set_i32(11, 4);
            ctx.ntime.set_i32(12, 1);
            ctx.ntime.set_i32(13, 2);
            ctx.ntime.set_i32(14, 3);
            ctx.ntime.set_i32(15, 4);
            ctx.ntime.set_i32(16, 1);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 30030011);
            ctx.system.set_i32(47, 40060022);
            ctx.system.set_i32(48, 50090030);
            ctx.system.set_i32(49, 20120041);
            ctx.system.set_i32(50, 30150002);
            ctx.system.set_i32(51, 40180010);
            ctx.system.set_i32(52, 50210021);
            ctx.system.set_i32(53, 20240032);
            ctx.system.set_i32(54, 30270040);
            let mut a_b: f32 = 2.500000_f32;
            let mut a_bbar: f32 = 2.000000_f32;
            let mut a_c: f32 = 0.500000_f32;
            let mut a_cbar: f32 = 2.250000_f32;
            let mut a_r: f32 = 1.500000_f32;
            let mut a_ientry: i32 = 2i32;
            let mut a_ncol: i32 = 1i32;
            let mut a_tim: f32 = 0.500000_f32;
            timeeq(&mut ctx, a_b, a_bbar, a_c, a_cbar, a_r, a_ientry, a_ncol, &mut a_tim);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     TIM({:4})={:08X}\n", 1, a_tim.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.ntime.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   NTIME({:4})={:08X}\n", w, v as u32));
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
            ctx.ntime = etch_f77_rt::WordBuf::new(2048);
            ctx.ntime.set_i32(1, 1);
            ctx.ntime.set_i32(2, 2);
            ctx.ntime.set_i32(3, 3);
            ctx.ntime.set_i32(4, 4);
            ctx.ntime.set_i32(5, 1);
            ctx.ntime.set_i32(6, 2);
            ctx.ntime.set_i32(7, 3);
            ctx.ntime.set_i32(8, 4);
            ctx.ntime.set_i32(9, 1);
            ctx.ntime.set_i32(10, 2);
            ctx.ntime.set_i32(11, 3);
            ctx.ntime.set_i32(12, 4);
            ctx.ntime.set_i32(13, 1);
            ctx.ntime.set_i32(14, 2);
            ctx.ntime.set_i32(15, 3);
            ctx.ntime.set_i32(16, 4);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 40030021);
            ctx.system.set_i32(47, 50060032);
            ctx.system.set_i32(48, 20090040);
            ctx.system.set_i32(49, 30120001);
            ctx.system.set_i32(50, 40150012);
            ctx.system.set_i32(51, 50180020);
            ctx.system.set_i32(52, 20210031);
            ctx.system.set_i32(53, 30240042);
            ctx.system.set_i32(54, 40270000);
            let mut a_b: f32 = -2.750000_f32;
            let mut a_bbar: f32 = -1.500000_f32;
            let mut a_c: f32 = 1.750000_f32;
            let mut a_cbar: f32 = -1.000000_f32;
            let mut a_r: f32 = -2.250000_f32;
            let mut a_ientry: i32 = 0i32;
            let mut a_ncol: i32 = 2i32;
            let mut a_tim: f32 = 3.250000_f32;
            timeeq(&mut ctx, a_b, a_bbar, a_c, a_cbar, a_r, a_ientry, a_ncol, &mut a_tim);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     TIM({:4})={:08X}\n", 1, a_tim.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.ntime.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   NTIME({:4})={:08X}\n", w, v as u32));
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
            ctx.ntime = etch_f77_rt::WordBuf::new(2048);
            ctx.ntime.set_i32(1, 4);
            ctx.ntime.set_i32(2, 1);
            ctx.ntime.set_i32(3, 2);
            ctx.ntime.set_i32(4, 3);
            ctx.ntime.set_i32(5, 4);
            ctx.ntime.set_i32(6, 1);
            ctx.ntime.set_i32(7, 2);
            ctx.ntime.set_i32(8, 3);
            ctx.ntime.set_i32(9, 4);
            ctx.ntime.set_i32(10, 1);
            ctx.ntime.set_i32(11, 2);
            ctx.ntime.set_i32(12, 3);
            ctx.ntime.set_i32(13, 4);
            ctx.ntime.set_i32(14, 1);
            ctx.ntime.set_i32(15, 2);
            ctx.ntime.set_i32(16, 3);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 50030031);
            ctx.system.set_i32(47, 20060042);
            ctx.system.set_i32(48, 30090000);
            ctx.system.set_i32(49, 40120011);
            ctx.system.set_i32(50, 50150022);
            ctx.system.set_i32(51, 20180030);
            ctx.system.set_i32(52, 30210041);
            ctx.system.set_i32(53, 40240002);
            ctx.system.set_i32(54, 50270010);
            let mut a_b: f32 = -1.750000_f32;
            let mut a_bbar: f32 = 2.750000_f32;
            let mut a_c: f32 = 3.750000_f32;
            let mut a_cbar: f32 = 3.500000_f32;
            let mut a_r: f32 = -3.750000_f32;
            let mut a_ientry: i32 = -2i32;
            let mut a_ncol: i32 = 2i32;
            let mut a_tim: f32 = -2.000000_f32;
            timeeq(&mut ctx, a_b, a_bbar, a_c, a_cbar, a_r, a_ientry, a_ncol, &mut a_tim);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     TIM({:4})={:08X}\n", 1, a_tim.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.ntime.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   NTIME({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/timeeq.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
