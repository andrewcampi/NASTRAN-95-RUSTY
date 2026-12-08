//! Port of `vendor/nastran95/mis/redu.f` (`SUBROUTINE REDU`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA NAME / 4HNAME /` (`0x454D414E`).
pub const NAME: i32 = etch_f77_rt::a4(b"NAME");
/// `DATA EQS / 4H= /` (`0x2020203D`).
pub const EQS: i32 = etch_f77_rt::a4(b"=   ");
/// `DATA BLANK / 4H /` (`0x20202020`).
pub const BLANK: i32 = etch_f77_rt::a4(b"    ");

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE REDU`.
pub fn redu(ctx: &mut crate::commons::Context, cdata: &[i32], nx: i32, ix: &[i32], nas: &mut i32, ias: &mut [i32], nvar: &mut i32, var: &mut [i32], ipre: &mut i32, ier: &mut i32) {
    let mut i: i32 = 0i32;
    let mut i2: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut keys: [i32; 6] = [etch_f77_rt::a4(b"NAMA"), etch_f77_rt::a4(b"NAMB"), etch_f77_rt::a4(b"NONA"), etch_f77_rt::a4(b"NONB"), etch_f77_rt::a4(b"PREC"), etch_f77_rt::a4(b"BOUN")];
    let mut nvx: i32 = 0i32;
    let mut __do_end_15: i32 = 0;
    let mut __do_step_15: i32 = 1;
    let mut __do_end_33: i32 = 0;
    let mut __do_step_33: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                i = 1;
                let __do_end_13 = 6;
                let __do_step_13 = 1;
                while (__do_step_13 > 0 && i <= __do_end_13) || (__do_step_13 < 0 && i >= __do_end_13) {
                    var[etch_f77_rt::f_idx2(1, i, 3)] = keys[etch_f77_rt::f_idx(i)];
                    i = i + __do_step_13;
                }
                (*nvar) = 18;
                i = 1;
                let __do_end_17 = 2;
                let __do_step_17 = 1;
                while (__do_step_17 > 0 && i <= __do_end_17) || (__do_step_17 < 0 && i >= __do_end_17) {
                    var[etch_f77_rt::f_idx2(2, i, 3)] = BLANK;
                    var[etch_f77_rt::f_idx2(3, i, 3)] = BLANK;
                    i = i + __do_step_17;
                }
                i = 3;
                let __do_end_20 = 6;
                let __do_step_20 = 1;
                while (__do_step_20 > 0 && i <= __do_end_20) || (__do_step_20 < 0 && i >= __do_end_20) {
                    var[etch_f77_rt::f_idx2(2, i, 3)] = -1;
                    var[etch_f77_rt::f_idx2(3, i, 3)] = 0;
                    i = i + __do_step_20;
                }
                // DECODE COMMAND
                i2 = 4;
                if cdata[etch_f77_rt::f_idx(5)] == EQS {
                    i2 = 6;
                }
                if cdata[etch_f77_rt::f_idx(1)]*2 < i2 {
                    __label = 100;
                    continue 'dispatch;
                }
                var[etch_f77_rt::f_idx2(2, 1, 3)] = cdata[etch_f77_rt::f_idx(i2)];
                var[etch_f77_rt::f_idx2(3, 1, 3)] = cdata[etch_f77_rt::f_idx(i2+1)];
                nvx = 6;
                i = 1;
                __do_end_15 = nx;
                __do_step_15 = 1;
                if (__do_step_15 > 0 && i <= __do_end_15) || (__do_step_15 < 0 && i >= __do_end_15) {
                    __label = 1000015;
                } else {
                    __label = 2000015;
                }
            }
            1000015 => {
                if ix[etch_f77_rt::f_idx2(1, i, 3)] != NAME {
                    __label = 35;
                    continue 'dispatch;
                }
                var[etch_f77_rt::f_idx2(2, 2, 3)] = ix[etch_f77_rt::f_idx2(2, i, 3)];
                var[etch_f77_rt::f_idx2(3, 2, 3)] = ix[etch_f77_rt::f_idx2(3, i, 3)];
                __label = 40;
                continue 'dispatch;
            }
            35 => {
                if ix[etch_f77_rt::f_idx2(1, i, 3)] != keys[etch_f77_rt::f_idx(6)] {
                    __label = 37;
                    continue 'dispatch;
                }
                var[etch_f77_rt::f_idx2(2, 6, 3)] = ix[etch_f77_rt::f_idx2(2, i, 3)];
                var[etch_f77_rt::f_idx2(3, 6, 3)] = ix[etch_f77_rt::f_idx2(3, i, 3)];
                __label = 40;
                continue 'dispatch;
            }
            37 => {
                nvx = nvx + 1;
                j = 1;
                let __do_end_47 = 3;
                let __do_step_47 = 1;
                while (__do_step_47 > 0 && j <= __do_end_47) || (__do_step_47 < 0 && j >= __do_end_47) {
                    var[etch_f77_rt::f_idx2(j, nvx, 3)] = ix[etch_f77_rt::f_idx2(j, i, 3)];
                    j = j + __do_step_47;
                }
                __label = 40;
            }
            40 => {
                i = i + __do_step_15;
                if (__do_step_15 > 0 && i <= __do_end_15) || (__do_step_15 < 0 && i >= __do_end_15) {
                    __label = 1000015;
                    continue 'dispatch;
                }
                __label = 2000015;
            }
            2000015 => {
                if var[etch_f77_rt::f_idx2(2, 2, 3)] == BLANK {
                    __label = 100;
                    continue 'dispatch;
                }
                if var[etch_f77_rt::f_idx2(3, 6, 3)] <= 0 {
                    __label = 120;
                    continue 'dispatch;
                }
                if (*ipre) <= 0 || (*ipre) > 2 {
                    (*ipre) = 1;
                }
                var[etch_f77_rt::f_idx2(3, 5, 3)] = (*ipre);
                // FIND STRUCTURE NUMBERS, B MAY NOT PRE-EXIST
                if (*nas) == 0 {
                    __label = 80;
                    continue 'dispatch;
                }
                i = 1;
                __do_end_33 = (*nas);
                __do_step_33 = 1;
                if (__do_step_33 > 0 && i <= __do_end_33) || (__do_step_33 < 0 && i >= __do_end_33) {
                    __label = 1000033;
                } else {
                    __label = 2000033;
                }
            }
            1000033 => {
                if var[etch_f77_rt::f_idx2(2, 1, 3)] != ias[etch_f77_rt::f_idx2(1, i, 2)] || var[etch_f77_rt::f_idx2(3, 1, 3)] != ias[etch_f77_rt::f_idx2(2, i, 2)] {
                    __label = 55;
                    continue 'dispatch;
                }
                var[etch_f77_rt::f_idx2(3, 3, 3)] = i;
                __label = 70;
                continue 'dispatch;
            }
            55 => {
                if var[etch_f77_rt::f_idx2(2, 2, 3)] == ias[etch_f77_rt::f_idx2(1, i, 2)] && var[etch_f77_rt::f_idx2(3, 2, 3)] == ias[etch_f77_rt::f_idx2(2, i, 2)] {
                    __label = 100;
                    continue 'dispatch;
                }
                __label = 70;
            }
            70 => {
                i = i + __do_step_33;
                if (__do_step_33 > 0 && i <= __do_end_33) || (__do_step_33 < 0 && i >= __do_end_33) {
                    __label = 1000033;
                    continue 'dispatch;
                }
                __label = 2000033;
            }
            2000033 => {
                __label = 80;
            }
            80 => {
                (*nas) = (*nas) + 1;
                var[etch_f77_rt::f_idx2(3, 4, 3)] = (*nas);
                ias[etch_f77_rt::f_idx2(1, (*nas), 2)] = var[etch_f77_rt::f_idx2(2, 2, 3)];
                ias[etch_f77_rt::f_idx2(2, (*nas), 2)] = var[etch_f77_rt::f_idx2(3, 2, 3)];
                if var[etch_f77_rt::f_idx2(3, 3, 3)] != 0 {
                    __label = 90;
                    continue 'dispatch;
                }
                (*nas) = (*nas) + 1;
                var[etch_f77_rt::f_idx2(3, 3, 3)] = (*nas);
                ias[etch_f77_rt::f_idx2(1, (*nas), 2)] = var[etch_f77_rt::f_idx2(2, 1, 3)];
                ias[etch_f77_rt::f_idx2(2, (*nas), 2)] = var[etch_f77_rt::f_idx2(3, 1, 3)];
                __label = 90;
            }
            90 => {
                (*ier) = 0;
                (*nvar) = nvx*3;
                return;
            }
            100 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.xmssg.get_str(1, 23)));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "A23,' 6614, ILLEGAL OR NON-EXISTANT STRUCTURE NAME USED ',        'ABOVE'", &__io_args);
                }
                __label = 130;
                continue 'dispatch;
            }
            120 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.xmssg.get_str(1, 23)));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "A23,' 6615, ILLEGAL BOUNDARY SET IDENTIFICATION NUMBER'", &__io_args);
                }
                __label = 130;
            }
            130 => {
                (*ier) = 1;
                return;
            }
            _ => break,
        }
    }
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn redu_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            ctx.xmssg = etch_f77_rt::WordBuf::new(2048);
            ctx.xmssg.set_i32(1, 2);
            ctx.xmssg.set_i32(2, 3);
            ctx.xmssg.set_i32(3, 4);
            ctx.xmssg.set_i32(4, 1);
            ctx.xmssg.set_i32(5, 2);
            ctx.xmssg.set_i32(6, 3);
            ctx.xmssg.set_i32(7, 4);
            ctx.xmssg.set_i32(8, 1);
            ctx.xmssg.set_i32(9, 2);
            ctx.xmssg.set_i32(10, 3);
            ctx.xmssg.set_i32(11, 4);
            ctx.xmssg.set_i32(12, 1);
            ctx.xmssg.set_i32(13, 2);
            ctx.xmssg.set_i32(14, 3);
            ctx.xmssg.set_i32(15, 4);
            ctx.xmssg.set_i32(16, 1);
            let mut a_cdata: Vec<i32> = vec![0i32; 2048];
            a_cdata[0] = 1i32;
            a_cdata[1] = 2i32;
            a_cdata[2] = 3i32;
            a_cdata[3] = 4i32;
            a_cdata[4] = 1i32;
            a_cdata[5] = 2i32;
            a_cdata[6] = 3i32;
            a_cdata[7] = 4i32;
            a_cdata[8] = 1i32;
            a_cdata[9] = 2i32;
            a_cdata[10] = 3i32;
            a_cdata[11] = 4i32;
            a_cdata[12] = 1i32;
            a_cdata[13] = 2i32;
            a_cdata[14] = 3i32;
            a_cdata[15] = 4i32;
            a_cdata[16] = 1i32;
            a_cdata[17] = 2i32;
            a_cdata[18] = 3i32;
            a_cdata[19] = 4i32;
            a_cdata[20] = 1i32;
            a_cdata[21] = 2i32;
            a_cdata[22] = 3i32;
            a_cdata[23] = 4i32;
            a_cdata[24] = 1i32;
            a_cdata[25] = 2i32;
            a_cdata[26] = 3i32;
            a_cdata[27] = 4i32;
            a_cdata[28] = 1i32;
            a_cdata[29] = 2i32;
            a_cdata[30] = 3i32;
            a_cdata[31] = 4i32;
            let mut a_nx: i32 = 1i32;
            let mut a_ix: Vec<i32> = vec![0i32; 2048];
            a_ix[0] = 1i32;
            a_ix[1] = 2i32;
            a_ix[2] = 3i32;
            a_ix[3] = 4i32;
            a_ix[4] = 1i32;
            a_ix[5] = 2i32;
            a_ix[6] = 3i32;
            a_ix[7] = 4i32;
            a_ix[8] = 1i32;
            a_ix[9] = 2i32;
            a_ix[10] = 3i32;
            a_ix[11] = 4i32;
            a_ix[12] = 1i32;
            a_ix[13] = 2i32;
            a_ix[14] = 3i32;
            a_ix[15] = 4i32;
            a_ix[16] = 1i32;
            a_ix[17] = 2i32;
            a_ix[18] = 3i32;
            a_ix[19] = 4i32;
            a_ix[20] = 1i32;
            a_ix[21] = 2i32;
            a_ix[22] = 3i32;
            a_ix[23] = 4i32;
            a_ix[24] = 1i32;
            a_ix[25] = 2i32;
            a_ix[26] = 3i32;
            a_ix[27] = 4i32;
            a_ix[28] = 1i32;
            a_ix[29] = 2i32;
            a_ix[30] = 3i32;
            a_ix[31] = 4i32;
            let mut a_nas: i32 = 3i32;
            let mut a_ias: Vec<i32> = vec![0i32; 2048];
            a_ias[0] = 1i32;
            a_ias[1] = 2i32;
            a_ias[2] = 3i32;
            a_ias[3] = 4i32;
            a_ias[4] = 1i32;
            a_ias[5] = 2i32;
            a_ias[6] = 3i32;
            a_ias[7] = 4i32;
            a_ias[8] = 1i32;
            a_ias[9] = 2i32;
            a_ias[10] = 3i32;
            a_ias[11] = 4i32;
            a_ias[12] = 1i32;
            a_ias[13] = 2i32;
            a_ias[14] = 3i32;
            a_ias[15] = 4i32;
            a_ias[16] = 1i32;
            a_ias[17] = 2i32;
            a_ias[18] = 3i32;
            a_ias[19] = 4i32;
            a_ias[20] = 1i32;
            a_ias[21] = 2i32;
            a_ias[22] = 3i32;
            a_ias[23] = 4i32;
            a_ias[24] = 1i32;
            a_ias[25] = 2i32;
            a_ias[26] = 3i32;
            a_ias[27] = 4i32;
            a_ias[28] = 1i32;
            a_ias[29] = 2i32;
            a_ias[30] = 3i32;
            a_ias[31] = 4i32;
            let mut a_nvar: i32 = 1i32;
            let mut a_var: Vec<i32> = vec![0i32; 2048];
            a_var[0] = 1i32;
            a_var[1] = 2i32;
            a_var[2] = 3i32;
            a_var[3] = 4i32;
            a_var[4] = 1i32;
            a_var[5] = 2i32;
            a_var[6] = 3i32;
            a_var[7] = 4i32;
            a_var[8] = 1i32;
            a_var[9] = 2i32;
            a_var[10] = 3i32;
            a_var[11] = 4i32;
            a_var[12] = 1i32;
            a_var[13] = 2i32;
            a_var[14] = 3i32;
            a_var[15] = 4i32;
            a_var[16] = 1i32;
            a_var[17] = 2i32;
            a_var[18] = 3i32;
            a_var[19] = 4i32;
            a_var[20] = 1i32;
            a_var[21] = 2i32;
            a_var[22] = 3i32;
            a_var[23] = 4i32;
            a_var[24] = 1i32;
            a_var[25] = 2i32;
            a_var[26] = 3i32;
            a_var[27] = 4i32;
            a_var[28] = 1i32;
            a_var[29] = 2i32;
            a_var[30] = 3i32;
            a_var[31] = 4i32;
            let mut a_ipre: i32 = 1i32;
            let mut a_ier: i32 = 2i32;
            redu(&mut ctx, &a_cdata, a_nx, &a_ix, &mut a_nas, &mut a_ias, &mut a_nvar, &mut a_var, &mut a_ipre, &mut a_ier);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     NAS({:4})={:08X}\n", 1, a_nas as u32));
            for (idx0, &val) in a_ias.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     IAS({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    NVAR({:4})={:08X}\n", 1, a_nvar as u32));
            for (idx0, &val) in a_var.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     VAR({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    IPRE({:4})={:08X}\n", 1, a_ipre as u32));
            out.push_str(&format!("     IER({:4})={:08X}\n", 1, a_ier as u32));
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            ctx.xmssg = etch_f77_rt::WordBuf::new(2048);
            ctx.xmssg.set_i32(1, 1);
            ctx.xmssg.set_i32(2, 2);
            ctx.xmssg.set_i32(3, 3);
            ctx.xmssg.set_i32(4, 4);
            ctx.xmssg.set_i32(5, 1);
            ctx.xmssg.set_i32(6, 2);
            ctx.xmssg.set_i32(7, 3);
            ctx.xmssg.set_i32(8, 4);
            ctx.xmssg.set_i32(9, 1);
            ctx.xmssg.set_i32(10, 2);
            ctx.xmssg.set_i32(11, 3);
            ctx.xmssg.set_i32(12, 4);
            ctx.xmssg.set_i32(13, 1);
            ctx.xmssg.set_i32(14, 2);
            ctx.xmssg.set_i32(15, 3);
            ctx.xmssg.set_i32(16, 4);
            let mut a_cdata: Vec<i32> = vec![0i32; 2048];
            a_cdata[0] = 4i32;
            a_cdata[1] = 1i32;
            a_cdata[2] = 2i32;
            a_cdata[3] = 3i32;
            a_cdata[4] = 4i32;
            a_cdata[5] = 1i32;
            a_cdata[6] = 2i32;
            a_cdata[7] = 3i32;
            a_cdata[8] = 4i32;
            a_cdata[9] = 1i32;
            a_cdata[10] = 2i32;
            a_cdata[11] = 3i32;
            a_cdata[12] = 4i32;
            a_cdata[13] = 1i32;
            a_cdata[14] = 2i32;
            a_cdata[15] = 3i32;
            a_cdata[16] = 4i32;
            a_cdata[17] = 1i32;
            a_cdata[18] = 2i32;
            a_cdata[19] = 3i32;
            a_cdata[20] = 4i32;
            a_cdata[21] = 1i32;
            a_cdata[22] = 2i32;
            a_cdata[23] = 3i32;
            a_cdata[24] = 4i32;
            a_cdata[25] = 1i32;
            a_cdata[26] = 2i32;
            a_cdata[27] = 3i32;
            a_cdata[28] = 4i32;
            a_cdata[29] = 1i32;
            a_cdata[30] = 2i32;
            a_cdata[31] = 3i32;
            let mut a_nx: i32 = 1i32;
            let mut a_ix: Vec<i32> = vec![0i32; 2048];
            a_ix[0] = 4i32;
            a_ix[1] = 1i32;
            a_ix[2] = 2i32;
            a_ix[3] = 3i32;
            a_ix[4] = 4i32;
            a_ix[5] = 1i32;
            a_ix[6] = 2i32;
            a_ix[7] = 3i32;
            a_ix[8] = 4i32;
            a_ix[9] = 1i32;
            a_ix[10] = 2i32;
            a_ix[11] = 3i32;
            a_ix[12] = 4i32;
            a_ix[13] = 1i32;
            a_ix[14] = 2i32;
            a_ix[15] = 3i32;
            a_ix[16] = 4i32;
            a_ix[17] = 1i32;
            a_ix[18] = 2i32;
            a_ix[19] = 3i32;
            a_ix[20] = 4i32;
            a_ix[21] = 1i32;
            a_ix[22] = 2i32;
            a_ix[23] = 3i32;
            a_ix[24] = 4i32;
            a_ix[25] = 1i32;
            a_ix[26] = 2i32;
            a_ix[27] = 3i32;
            a_ix[28] = 4i32;
            a_ix[29] = 1i32;
            a_ix[30] = 2i32;
            a_ix[31] = 3i32;
            let mut a_nas: i32 = 1i32;
            let mut a_ias: Vec<i32> = vec![0i32; 2048];
            a_ias[0] = 4i32;
            a_ias[1] = 1i32;
            a_ias[2] = 2i32;
            a_ias[3] = 3i32;
            a_ias[4] = 4i32;
            a_ias[5] = 1i32;
            a_ias[6] = 2i32;
            a_ias[7] = 3i32;
            a_ias[8] = 4i32;
            a_ias[9] = 1i32;
            a_ias[10] = 2i32;
            a_ias[11] = 3i32;
            a_ias[12] = 4i32;
            a_ias[13] = 1i32;
            a_ias[14] = 2i32;
            a_ias[15] = 3i32;
            a_ias[16] = 4i32;
            a_ias[17] = 1i32;
            a_ias[18] = 2i32;
            a_ias[19] = 3i32;
            a_ias[20] = 4i32;
            a_ias[21] = 1i32;
            a_ias[22] = 2i32;
            a_ias[23] = 3i32;
            a_ias[24] = 4i32;
            a_ias[25] = 1i32;
            a_ias[26] = 2i32;
            a_ias[27] = 3i32;
            a_ias[28] = 4i32;
            a_ias[29] = 1i32;
            a_ias[30] = 2i32;
            a_ias[31] = 3i32;
            let mut a_nvar: i32 = 1i32;
            let mut a_var: Vec<i32> = vec![0i32; 2048];
            a_var[0] = 4i32;
            a_var[1] = 1i32;
            a_var[2] = 2i32;
            a_var[3] = 3i32;
            a_var[4] = 4i32;
            a_var[5] = 1i32;
            a_var[6] = 2i32;
            a_var[7] = 3i32;
            a_var[8] = 4i32;
            a_var[9] = 1i32;
            a_var[10] = 2i32;
            a_var[11] = 3i32;
            a_var[12] = 4i32;
            a_var[13] = 1i32;
            a_var[14] = 2i32;
            a_var[15] = 3i32;
            a_var[16] = 4i32;
            a_var[17] = 1i32;
            a_var[18] = 2i32;
            a_var[19] = 3i32;
            a_var[20] = 4i32;
            a_var[21] = 1i32;
            a_var[22] = 2i32;
            a_var[23] = 3i32;
            a_var[24] = 4i32;
            a_var[25] = 1i32;
            a_var[26] = 2i32;
            a_var[27] = 3i32;
            a_var[28] = 4i32;
            a_var[29] = 1i32;
            a_var[30] = 2i32;
            a_var[31] = 3i32;
            let mut a_ipre: i32 = 2i32;
            let mut a_ier: i32 = 1i32;
            redu(&mut ctx, &a_cdata, a_nx, &a_ix, &mut a_nas, &mut a_ias, &mut a_nvar, &mut a_var, &mut a_ipre, &mut a_ier);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     NAS({:4})={:08X}\n", 1, a_nas as u32));
            for (idx0, &val) in a_ias.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     IAS({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    NVAR({:4})={:08X}\n", 1, a_nvar as u32));
            for (idx0, &val) in a_var.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     VAR({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    IPRE({:4})={:08X}\n", 1, a_ipre as u32));
            out.push_str(&format!("     IER({:4})={:08X}\n", 1, a_ier as u32));
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            ctx.xmssg = etch_f77_rt::WordBuf::new(2048);
            ctx.xmssg.set_i32(1, 4);
            ctx.xmssg.set_i32(2, 1);
            ctx.xmssg.set_i32(3, 2);
            ctx.xmssg.set_i32(4, 3);
            ctx.xmssg.set_i32(5, 4);
            ctx.xmssg.set_i32(6, 1);
            ctx.xmssg.set_i32(7, 2);
            ctx.xmssg.set_i32(8, 3);
            ctx.xmssg.set_i32(9, 4);
            ctx.xmssg.set_i32(10, 1);
            ctx.xmssg.set_i32(11, 2);
            ctx.xmssg.set_i32(12, 3);
            ctx.xmssg.set_i32(13, 4);
            ctx.xmssg.set_i32(14, 1);
            ctx.xmssg.set_i32(15, 2);
            ctx.xmssg.set_i32(16, 3);
            let mut a_cdata: Vec<i32> = vec![0i32; 2048];
            a_cdata[0] = 3i32;
            a_cdata[1] = 4i32;
            a_cdata[2] = 1i32;
            a_cdata[3] = 2i32;
            a_cdata[4] = 3i32;
            a_cdata[5] = 4i32;
            a_cdata[6] = 1i32;
            a_cdata[7] = 2i32;
            a_cdata[8] = 3i32;
            a_cdata[9] = 4i32;
            a_cdata[10] = 1i32;
            a_cdata[11] = 2i32;
            a_cdata[12] = 3i32;
            a_cdata[13] = 4i32;
            a_cdata[14] = 1i32;
            a_cdata[15] = 2i32;
            a_cdata[16] = 3i32;
            a_cdata[17] = 4i32;
            a_cdata[18] = 1i32;
            a_cdata[19] = 2i32;
            a_cdata[20] = 3i32;
            a_cdata[21] = 4i32;
            a_cdata[22] = 1i32;
            a_cdata[23] = 2i32;
            a_cdata[24] = 3i32;
            a_cdata[25] = 4i32;
            a_cdata[26] = 1i32;
            a_cdata[27] = 2i32;
            a_cdata[28] = 3i32;
            a_cdata[29] = 4i32;
            a_cdata[30] = 1i32;
            a_cdata[31] = 2i32;
            let mut a_nx: i32 = 2i32;
            let mut a_ix: Vec<i32> = vec![0i32; 2048];
            a_ix[0] = 3i32;
            a_ix[1] = 4i32;
            a_ix[2] = 1i32;
            a_ix[3] = 2i32;
            a_ix[4] = 3i32;
            a_ix[5] = 4i32;
            a_ix[6] = 1i32;
            a_ix[7] = 2i32;
            a_ix[8] = 3i32;
            a_ix[9] = 4i32;
            a_ix[10] = 1i32;
            a_ix[11] = 2i32;
            a_ix[12] = 3i32;
            a_ix[13] = 4i32;
            a_ix[14] = 1i32;
            a_ix[15] = 2i32;
            a_ix[16] = 3i32;
            a_ix[17] = 4i32;
            a_ix[18] = 1i32;
            a_ix[19] = 2i32;
            a_ix[20] = 3i32;
            a_ix[21] = 4i32;
            a_ix[22] = 1i32;
            a_ix[23] = 2i32;
            a_ix[24] = 3i32;
            a_ix[25] = 4i32;
            a_ix[26] = 1i32;
            a_ix[27] = 2i32;
            a_ix[28] = 3i32;
            a_ix[29] = 4i32;
            a_ix[30] = 1i32;
            a_ix[31] = 2i32;
            let mut a_nas: i32 = 1i32;
            let mut a_ias: Vec<i32> = vec![0i32; 2048];
            a_ias[0] = 3i32;
            a_ias[1] = 4i32;
            a_ias[2] = 1i32;
            a_ias[3] = 2i32;
            a_ias[4] = 3i32;
            a_ias[5] = 4i32;
            a_ias[6] = 1i32;
            a_ias[7] = 2i32;
            a_ias[8] = 3i32;
            a_ias[9] = 4i32;
            a_ias[10] = 1i32;
            a_ias[11] = 2i32;
            a_ias[12] = 3i32;
            a_ias[13] = 4i32;
            a_ias[14] = 1i32;
            a_ias[15] = 2i32;
            a_ias[16] = 3i32;
            a_ias[17] = 4i32;
            a_ias[18] = 1i32;
            a_ias[19] = 2i32;
            a_ias[20] = 3i32;
            a_ias[21] = 4i32;
            a_ias[22] = 1i32;
            a_ias[23] = 2i32;
            a_ias[24] = 3i32;
            a_ias[25] = 4i32;
            a_ias[26] = 1i32;
            a_ias[27] = 2i32;
            a_ias[28] = 3i32;
            a_ias[29] = 4i32;
            a_ias[30] = 1i32;
            a_ias[31] = 2i32;
            let mut a_nvar: i32 = 4i32;
            let mut a_var: Vec<i32> = vec![0i32; 2048];
            a_var[0] = 3i32;
            a_var[1] = 4i32;
            a_var[2] = 1i32;
            a_var[3] = 2i32;
            a_var[4] = 3i32;
            a_var[5] = 4i32;
            a_var[6] = 1i32;
            a_var[7] = 2i32;
            a_var[8] = 3i32;
            a_var[9] = 4i32;
            a_var[10] = 1i32;
            a_var[11] = 2i32;
            a_var[12] = 3i32;
            a_var[13] = 4i32;
            a_var[14] = 1i32;
            a_var[15] = 2i32;
            a_var[16] = 3i32;
            a_var[17] = 4i32;
            a_var[18] = 1i32;
            a_var[19] = 2i32;
            a_var[20] = 3i32;
            a_var[21] = 4i32;
            a_var[22] = 1i32;
            a_var[23] = 2i32;
            a_var[24] = 3i32;
            a_var[25] = 4i32;
            a_var[26] = 1i32;
            a_var[27] = 2i32;
            a_var[28] = 3i32;
            a_var[29] = 4i32;
            a_var[30] = 1i32;
            a_var[31] = 2i32;
            let mut a_ipre: i32 = 1i32;
            let mut a_ier: i32 = 1i32;
            redu(&mut ctx, &a_cdata, a_nx, &a_ix, &mut a_nas, &mut a_ias, &mut a_nvar, &mut a_var, &mut a_ipre, &mut a_ier);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     NAS({:4})={:08X}\n", 1, a_nas as u32));
            for (idx0, &val) in a_ias.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     IAS({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    NVAR({:4})={:08X}\n", 1, a_nvar as u32));
            for (idx0, &val) in a_var.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     VAR({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    IPRE({:4})={:08X}\n", 1, a_ipre as u32));
            out.push_str(&format!("     IER({:4})={:08X}\n", 1, a_ier as u32));
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/redu.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
