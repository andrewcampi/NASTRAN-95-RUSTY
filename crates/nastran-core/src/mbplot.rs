//! Port of `vendor/nastran95/mis/mbplot.f` (`SUBROUTINE MBPLOT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA BLANK / 1H /` (`0x20202020`).
pub const BLANK: f32 = f32::from_bits((etch_f77_rt::a4(b"    ")) as u32);
/// `DATA DIA / 1H. /` (`0x2020202E`).
pub const DIA: f32 = f32::from_bits((etch_f77_rt::a4(b".   ")) as u32);
/// `DATA WG / 1HS /` (`0x20202053`).
pub const WG: f32 = f32::from_bits((etch_f77_rt::a4(b"S   ")) as u32);
/// `DATA FP / 1H1 /` (`0x20202031`).
pub const FP: f32 = f32::from_bits((etch_f77_rt::a4(b"1   ")) as u32);
/// `DATA TP / 1H2 /` (`0x20202032`).
pub const TP: f32 = f32::from_bits((etch_f77_rt::a4(b"2   ")) as u32);
/// `DATA WK / 1H, /` (`0x2020202C`).
pub const WK: f32 = f32::from_bits((etch_f77_rt::a4(b",   ")) as u32);

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE MBPLOT`.
pub fn mbplot(ctx: &mut crate::commons::Context, nw1: &[i32], nd1: &[i32], nwn: &[i32], nc21: &[i32], nc2n: &[i32], nc1: &[i32], ncn: &[i32], ndn: &[i32]) {
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut ncbmx: i32 = 0i32;
    let mut nsbm: i32 = 0i32;
    let mut pl: [f32; 50] = [0.0f32; 50];
    let mut __do_end_3: i32 = 0;
    let mut __do_step_3: i32 = 1;
    let mut __do_end_4: i32 = 0;
    let mut __do_step_4: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                nsbm = i32::max(ctx.mboxc.get_i32(22), ctx.mboxc.get_i32(23));
                ncbmx = i32::max(ctx.mboxc.get_i32(21), 5);
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.mboxc.get_f32(13)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.mboxc.get_f32(19)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.mboxc.get_f32(18)));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "1H1,29X,'GRAPHIC DISPLAY OF REGIONS ON MAIN SEMISPAN',        /10X,11HMACH NUMBER ,F8.3,11X,9HBOX WIDTH ,F11.6 ,10X,        10HBOX LENGTH ,F11.6, //", &__io_args);
                }
                i = 1;
                __do_end_3 = ncbmx;
                __do_step_3 = 1;
                if (__do_step_3 > 0 && i <= __do_end_3) || (__do_step_3 < 0 && i >= __do_end_3) {
                    __label = 1000003;
                } else {
                    __label = 2000003;
                }
            }
            1000003 => {
                j = 1;
                __do_end_4 = nsbm;
                __do_step_4 = 1;
                if (__do_step_4 > 0 && j <= __do_end_4) || (__do_step_4 < 0 && j >= __do_end_4) {
                    __label = 1000004;
                } else {
                    __label = 2000004;
                }
            }
            1000004 => {
                pl[etch_f77_rt::f_idx(j)] = BLANK;
                if j > ctx.mboxc.get_i32(22) {
                    __label = 1500;
                    continue 'dispatch;
                }
                if i >= nw1[etch_f77_rt::f_idx(j)] {
                    __label = 1100;
                    continue 'dispatch;
                }
                if i < nd1[etch_f77_rt::f_idx(j)] {
                    __label = 1900;
                    continue 'dispatch;
                }
                pl[etch_f77_rt::f_idx(j)] = DIA;
                __label = 1900;
                continue 'dispatch;
            }
            1100 => {
                if i > nwn[etch_f77_rt::f_idx(j)] {
                    __label = 1300;
                    continue 'dispatch;
                }
                if i >= nc21[etch_f77_rt::f_idx(j)] && i <= nc2n[etch_f77_rt::f_idx(j)] {
                    __label = 1150;
                    continue 'dispatch;
                }
                if i >= nc1[etch_f77_rt::f_idx(j)] && i <= ncn[etch_f77_rt::f_idx(j)] {
                    __label = 1200;
                    continue 'dispatch;
                }
                pl[etch_f77_rt::f_idx(j)] = WG;
                __label = 1900;
                continue 'dispatch;
            }
            1150 => {
                pl[etch_f77_rt::f_idx(j)] = TP;
                __label = 1900;
                continue 'dispatch;
            }
            1200 => {
                pl[etch_f77_rt::f_idx(j)] = FP;
                __label = 1900;
                continue 'dispatch;
            }
            1300 => {
                if i > ndn[etch_f77_rt::f_idx(j)] {
                    __label = 1900;
                    continue 'dispatch;
                }
                pl[etch_f77_rt::f_idx(j)] = WK;
                __label = 1900;
                continue 'dispatch;
            }
            1500 => {
                if (i >= nd1[etch_f77_rt::f_idx(j)] && i <= ndn[etch_f77_rt::f_idx(j)]) || (i >= nc1[etch_f77_rt::f_idx(j)] && i <= ncn[etch_f77_rt::f_idx(j)]) {
                    pl[etch_f77_rt::f_idx(j)] = DIA;
                }
                __label = 1900;
                continue 'dispatch;
            }
            1900 => {
                j = j + __do_step_4;
                if (__do_step_4 > 0 && j <= __do_end_4) || (__do_step_4 < 0 && j >= __do_end_4) {
                    __label = 1000004;
                    continue 'dispatch;
                }
                __label = 2000004;
            }
            2000004 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    j = 1;
                    let __ido_end_0 = nsbm;
                    let __ido_step_0 = 1;
                    while (__ido_step_0 > 0 && j <= __ido_end_0) || (__ido_step_0 < 0 && j >= __ido_end_0) {
                        etch_f77_rt::push_fmt_arg(&mut __io_args, &(pl[etch_f77_rt::f_idx(j)]));
                        j = j + __ido_step_0;
                    }
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "30X,50A1", &__io_args);
                }
                if i > 5 {
                    __label = 3100;
                    continue 'dispatch;
                }
                match i {
                    1 => { __label = 2100; continue 'dispatch; }
                    2 => { __label = 2300; continue 'dispatch; }
                    3 => { __label = 2500; continue 'dispatch; }
                    4 => { __label = 2700; continue 'dispatch; }
                    5 => { __label = 2900; continue 'dispatch; }
                    _ => {}
                }
                __label = 2100;
            }
            2100 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "1H+,84X,9HS    MAIN ", &__io_args);
                }
                __label = 3100;
                continue 'dispatch;
            }
            2300 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "1H+,84X,11H1    CNTRL1 ", &__io_args);
                }
                __label = 3100;
                continue 'dispatch;
            }
            2500 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "1H+,84X,11H2    CNTRL2 ", &__io_args);
                }
                __label = 3100;
                continue 'dispatch;
            }
            2700 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "1H+,84X,14H.    DIAPHRAGM ", &__io_args);
                }
                __label = 3100;
                continue 'dispatch;
            }
            2900 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "1H+,84X,9H,    WAKE ", &__io_args);
                }
                __label = 3100;
            }
            3100 => {
                i = i + __do_step_3;
                if (__do_step_3 > 0 && i <= __do_end_3) || (__do_step_3 < 0 && i >= __do_end_3) {
                    __label = 1000003;
                    continue 'dispatch;
                }
                __label = 2000003;
            }
            2000003 => {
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
    fn mbplot_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.mboxc = etch_f77_rt::WordBuf::new(2048);
            ctx.mboxc.set_i32(1, 2);
            ctx.mboxc.set_i32(2, 3);
            ctx.mboxc.set_i32(3, 4);
            ctx.mboxc.set_i32(4, 1);
            ctx.mboxc.set_i32(5, 2);
            ctx.mboxc.set_i32(6, 3);
            ctx.mboxc.set_i32(7, 4);
            ctx.mboxc.set_i32(8, 1);
            ctx.mboxc.set_i32(9, 2);
            ctx.mboxc.set_i32(10, 3);
            ctx.mboxc.set_i32(11, 4);
            ctx.mboxc.set_i32(12, 1);
            ctx.mboxc.set_i32(13, 2);
            ctx.mboxc.set_i32(14, 3);
            ctx.mboxc.set_i32(15, 4);
            ctx.mboxc.set_i32(16, 1);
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
            let mut a_nw1: Vec<i32> = vec![0i32; 2048];
            a_nw1[0] = 1i32;
            a_nw1[1] = 2i32;
            a_nw1[2] = 3i32;
            a_nw1[3] = 4i32;
            a_nw1[4] = 1i32;
            a_nw1[5] = 2i32;
            a_nw1[6] = 3i32;
            a_nw1[7] = 4i32;
            a_nw1[8] = 1i32;
            a_nw1[9] = 2i32;
            a_nw1[10] = 3i32;
            a_nw1[11] = 4i32;
            a_nw1[12] = 1i32;
            a_nw1[13] = 2i32;
            a_nw1[14] = 3i32;
            a_nw1[15] = 4i32;
            a_nw1[16] = 1i32;
            a_nw1[17] = 2i32;
            a_nw1[18] = 3i32;
            a_nw1[19] = 4i32;
            a_nw1[20] = 1i32;
            a_nw1[21] = 2i32;
            a_nw1[22] = 3i32;
            a_nw1[23] = 4i32;
            a_nw1[24] = 1i32;
            a_nw1[25] = 2i32;
            a_nw1[26] = 3i32;
            a_nw1[27] = 4i32;
            a_nw1[28] = 1i32;
            a_nw1[29] = 2i32;
            a_nw1[30] = 3i32;
            a_nw1[31] = 4i32;
            let mut a_nd1: Vec<i32> = vec![0i32; 2048];
            a_nd1[0] = 1i32;
            a_nd1[1] = 2i32;
            a_nd1[2] = 3i32;
            a_nd1[3] = 4i32;
            a_nd1[4] = 1i32;
            a_nd1[5] = 2i32;
            a_nd1[6] = 3i32;
            a_nd1[7] = 4i32;
            a_nd1[8] = 1i32;
            a_nd1[9] = 2i32;
            a_nd1[10] = 3i32;
            a_nd1[11] = 4i32;
            a_nd1[12] = 1i32;
            a_nd1[13] = 2i32;
            a_nd1[14] = 3i32;
            a_nd1[15] = 4i32;
            a_nd1[16] = 1i32;
            a_nd1[17] = 2i32;
            a_nd1[18] = 3i32;
            a_nd1[19] = 4i32;
            a_nd1[20] = 1i32;
            a_nd1[21] = 2i32;
            a_nd1[22] = 3i32;
            a_nd1[23] = 4i32;
            a_nd1[24] = 1i32;
            a_nd1[25] = 2i32;
            a_nd1[26] = 3i32;
            a_nd1[27] = 4i32;
            a_nd1[28] = 1i32;
            a_nd1[29] = 2i32;
            a_nd1[30] = 3i32;
            a_nd1[31] = 4i32;
            let mut a_nwn: Vec<i32> = vec![0i32; 2048];
            a_nwn[0] = 1i32;
            a_nwn[1] = 2i32;
            a_nwn[2] = 3i32;
            a_nwn[3] = 4i32;
            a_nwn[4] = 1i32;
            a_nwn[5] = 2i32;
            a_nwn[6] = 3i32;
            a_nwn[7] = 4i32;
            a_nwn[8] = 1i32;
            a_nwn[9] = 2i32;
            a_nwn[10] = 3i32;
            a_nwn[11] = 4i32;
            a_nwn[12] = 1i32;
            a_nwn[13] = 2i32;
            a_nwn[14] = 3i32;
            a_nwn[15] = 4i32;
            a_nwn[16] = 1i32;
            a_nwn[17] = 2i32;
            a_nwn[18] = 3i32;
            a_nwn[19] = 4i32;
            a_nwn[20] = 1i32;
            a_nwn[21] = 2i32;
            a_nwn[22] = 3i32;
            a_nwn[23] = 4i32;
            a_nwn[24] = 1i32;
            a_nwn[25] = 2i32;
            a_nwn[26] = 3i32;
            a_nwn[27] = 4i32;
            a_nwn[28] = 1i32;
            a_nwn[29] = 2i32;
            a_nwn[30] = 3i32;
            a_nwn[31] = 4i32;
            let mut a_nc21: Vec<i32> = vec![0i32; 2048];
            a_nc21[0] = 1i32;
            a_nc21[1] = 2i32;
            a_nc21[2] = 3i32;
            a_nc21[3] = 4i32;
            a_nc21[4] = 1i32;
            a_nc21[5] = 2i32;
            a_nc21[6] = 3i32;
            a_nc21[7] = 4i32;
            a_nc21[8] = 1i32;
            a_nc21[9] = 2i32;
            a_nc21[10] = 3i32;
            a_nc21[11] = 4i32;
            a_nc21[12] = 1i32;
            a_nc21[13] = 2i32;
            a_nc21[14] = 3i32;
            a_nc21[15] = 4i32;
            a_nc21[16] = 1i32;
            a_nc21[17] = 2i32;
            a_nc21[18] = 3i32;
            a_nc21[19] = 4i32;
            a_nc21[20] = 1i32;
            a_nc21[21] = 2i32;
            a_nc21[22] = 3i32;
            a_nc21[23] = 4i32;
            a_nc21[24] = 1i32;
            a_nc21[25] = 2i32;
            a_nc21[26] = 3i32;
            a_nc21[27] = 4i32;
            a_nc21[28] = 1i32;
            a_nc21[29] = 2i32;
            a_nc21[30] = 3i32;
            a_nc21[31] = 4i32;
            let mut a_nc2n: Vec<i32> = vec![0i32; 2048];
            a_nc2n[0] = 1i32;
            a_nc2n[1] = 2i32;
            a_nc2n[2] = 3i32;
            a_nc2n[3] = 4i32;
            a_nc2n[4] = 1i32;
            a_nc2n[5] = 2i32;
            a_nc2n[6] = 3i32;
            a_nc2n[7] = 4i32;
            a_nc2n[8] = 1i32;
            a_nc2n[9] = 2i32;
            a_nc2n[10] = 3i32;
            a_nc2n[11] = 4i32;
            a_nc2n[12] = 1i32;
            a_nc2n[13] = 2i32;
            a_nc2n[14] = 3i32;
            a_nc2n[15] = 4i32;
            a_nc2n[16] = 1i32;
            a_nc2n[17] = 2i32;
            a_nc2n[18] = 3i32;
            a_nc2n[19] = 4i32;
            a_nc2n[20] = 1i32;
            a_nc2n[21] = 2i32;
            a_nc2n[22] = 3i32;
            a_nc2n[23] = 4i32;
            a_nc2n[24] = 1i32;
            a_nc2n[25] = 2i32;
            a_nc2n[26] = 3i32;
            a_nc2n[27] = 4i32;
            a_nc2n[28] = 1i32;
            a_nc2n[29] = 2i32;
            a_nc2n[30] = 3i32;
            a_nc2n[31] = 4i32;
            let mut a_nc1: Vec<i32> = vec![0i32; 2048];
            a_nc1[0] = 1i32;
            a_nc1[1] = 2i32;
            a_nc1[2] = 3i32;
            a_nc1[3] = 4i32;
            a_nc1[4] = 1i32;
            a_nc1[5] = 2i32;
            a_nc1[6] = 3i32;
            a_nc1[7] = 4i32;
            a_nc1[8] = 1i32;
            a_nc1[9] = 2i32;
            a_nc1[10] = 3i32;
            a_nc1[11] = 4i32;
            a_nc1[12] = 1i32;
            a_nc1[13] = 2i32;
            a_nc1[14] = 3i32;
            a_nc1[15] = 4i32;
            a_nc1[16] = 1i32;
            a_nc1[17] = 2i32;
            a_nc1[18] = 3i32;
            a_nc1[19] = 4i32;
            a_nc1[20] = 1i32;
            a_nc1[21] = 2i32;
            a_nc1[22] = 3i32;
            a_nc1[23] = 4i32;
            a_nc1[24] = 1i32;
            a_nc1[25] = 2i32;
            a_nc1[26] = 3i32;
            a_nc1[27] = 4i32;
            a_nc1[28] = 1i32;
            a_nc1[29] = 2i32;
            a_nc1[30] = 3i32;
            a_nc1[31] = 4i32;
            let mut a_ncn: Vec<i32> = vec![0i32; 2048];
            a_ncn[0] = 1i32;
            a_ncn[1] = 2i32;
            a_ncn[2] = 3i32;
            a_ncn[3] = 4i32;
            a_ncn[4] = 1i32;
            a_ncn[5] = 2i32;
            a_ncn[6] = 3i32;
            a_ncn[7] = 4i32;
            a_ncn[8] = 1i32;
            a_ncn[9] = 2i32;
            a_ncn[10] = 3i32;
            a_ncn[11] = 4i32;
            a_ncn[12] = 1i32;
            a_ncn[13] = 2i32;
            a_ncn[14] = 3i32;
            a_ncn[15] = 4i32;
            a_ncn[16] = 1i32;
            a_ncn[17] = 2i32;
            a_ncn[18] = 3i32;
            a_ncn[19] = 4i32;
            a_ncn[20] = 1i32;
            a_ncn[21] = 2i32;
            a_ncn[22] = 3i32;
            a_ncn[23] = 4i32;
            a_ncn[24] = 1i32;
            a_ncn[25] = 2i32;
            a_ncn[26] = 3i32;
            a_ncn[27] = 4i32;
            a_ncn[28] = 1i32;
            a_ncn[29] = 2i32;
            a_ncn[30] = 3i32;
            a_ncn[31] = 4i32;
            let mut a_ndn: Vec<i32> = vec![0i32; 2048];
            a_ndn[0] = 1i32;
            a_ndn[1] = 2i32;
            a_ndn[2] = 3i32;
            a_ndn[3] = 4i32;
            a_ndn[4] = 1i32;
            a_ndn[5] = 2i32;
            a_ndn[6] = 3i32;
            a_ndn[7] = 4i32;
            a_ndn[8] = 1i32;
            a_ndn[9] = 2i32;
            a_ndn[10] = 3i32;
            a_ndn[11] = 4i32;
            a_ndn[12] = 1i32;
            a_ndn[13] = 2i32;
            a_ndn[14] = 3i32;
            a_ndn[15] = 4i32;
            a_ndn[16] = 1i32;
            a_ndn[17] = 2i32;
            a_ndn[18] = 3i32;
            a_ndn[19] = 4i32;
            a_ndn[20] = 1i32;
            a_ndn[21] = 2i32;
            a_ndn[22] = 3i32;
            a_ndn[23] = 4i32;
            a_ndn[24] = 1i32;
            a_ndn[25] = 2i32;
            a_ndn[26] = 3i32;
            a_ndn[27] = 4i32;
            a_ndn[28] = 1i32;
            a_ndn[29] = 2i32;
            a_ndn[30] = 3i32;
            a_ndn[31] = 4i32;
            mbplot(&mut ctx, &a_nw1, &a_nd1, &a_nwn, &a_nc21, &a_nc2n, &a_nc1, &a_ncn, &a_ndn);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.mboxc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   MBOXC({:4})={:08X}\n", w, v as u32));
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
            ctx.mboxc = etch_f77_rt::WordBuf::new(2048);
            ctx.mboxc.set_i32(1, 1);
            ctx.mboxc.set_i32(2, 2);
            ctx.mboxc.set_i32(3, 3);
            ctx.mboxc.set_i32(4, 4);
            ctx.mboxc.set_i32(5, 1);
            ctx.mboxc.set_i32(6, 2);
            ctx.mboxc.set_i32(7, 3);
            ctx.mboxc.set_i32(8, 4);
            ctx.mboxc.set_i32(9, 1);
            ctx.mboxc.set_i32(10, 2);
            ctx.mboxc.set_i32(11, 3);
            ctx.mboxc.set_i32(12, 4);
            ctx.mboxc.set_i32(13, 1);
            ctx.mboxc.set_i32(14, 2);
            ctx.mboxc.set_i32(15, 3);
            ctx.mboxc.set_i32(16, 4);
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
            let mut a_nw1: Vec<i32> = vec![0i32; 2048];
            a_nw1[0] = 4i32;
            a_nw1[1] = 1i32;
            a_nw1[2] = 2i32;
            a_nw1[3] = 3i32;
            a_nw1[4] = 4i32;
            a_nw1[5] = 1i32;
            a_nw1[6] = 2i32;
            a_nw1[7] = 3i32;
            a_nw1[8] = 4i32;
            a_nw1[9] = 1i32;
            a_nw1[10] = 2i32;
            a_nw1[11] = 3i32;
            a_nw1[12] = 4i32;
            a_nw1[13] = 1i32;
            a_nw1[14] = 2i32;
            a_nw1[15] = 3i32;
            a_nw1[16] = 4i32;
            a_nw1[17] = 1i32;
            a_nw1[18] = 2i32;
            a_nw1[19] = 3i32;
            a_nw1[20] = 4i32;
            a_nw1[21] = 1i32;
            a_nw1[22] = 2i32;
            a_nw1[23] = 3i32;
            a_nw1[24] = 4i32;
            a_nw1[25] = 1i32;
            a_nw1[26] = 2i32;
            a_nw1[27] = 3i32;
            a_nw1[28] = 4i32;
            a_nw1[29] = 1i32;
            a_nw1[30] = 2i32;
            a_nw1[31] = 3i32;
            let mut a_nd1: Vec<i32> = vec![0i32; 2048];
            a_nd1[0] = 4i32;
            a_nd1[1] = 1i32;
            a_nd1[2] = 2i32;
            a_nd1[3] = 3i32;
            a_nd1[4] = 4i32;
            a_nd1[5] = 1i32;
            a_nd1[6] = 2i32;
            a_nd1[7] = 3i32;
            a_nd1[8] = 4i32;
            a_nd1[9] = 1i32;
            a_nd1[10] = 2i32;
            a_nd1[11] = 3i32;
            a_nd1[12] = 4i32;
            a_nd1[13] = 1i32;
            a_nd1[14] = 2i32;
            a_nd1[15] = 3i32;
            a_nd1[16] = 4i32;
            a_nd1[17] = 1i32;
            a_nd1[18] = 2i32;
            a_nd1[19] = 3i32;
            a_nd1[20] = 4i32;
            a_nd1[21] = 1i32;
            a_nd1[22] = 2i32;
            a_nd1[23] = 3i32;
            a_nd1[24] = 4i32;
            a_nd1[25] = 1i32;
            a_nd1[26] = 2i32;
            a_nd1[27] = 3i32;
            a_nd1[28] = 4i32;
            a_nd1[29] = 1i32;
            a_nd1[30] = 2i32;
            a_nd1[31] = 3i32;
            let mut a_nwn: Vec<i32> = vec![0i32; 2048];
            a_nwn[0] = 4i32;
            a_nwn[1] = 1i32;
            a_nwn[2] = 2i32;
            a_nwn[3] = 3i32;
            a_nwn[4] = 4i32;
            a_nwn[5] = 1i32;
            a_nwn[6] = 2i32;
            a_nwn[7] = 3i32;
            a_nwn[8] = 4i32;
            a_nwn[9] = 1i32;
            a_nwn[10] = 2i32;
            a_nwn[11] = 3i32;
            a_nwn[12] = 4i32;
            a_nwn[13] = 1i32;
            a_nwn[14] = 2i32;
            a_nwn[15] = 3i32;
            a_nwn[16] = 4i32;
            a_nwn[17] = 1i32;
            a_nwn[18] = 2i32;
            a_nwn[19] = 3i32;
            a_nwn[20] = 4i32;
            a_nwn[21] = 1i32;
            a_nwn[22] = 2i32;
            a_nwn[23] = 3i32;
            a_nwn[24] = 4i32;
            a_nwn[25] = 1i32;
            a_nwn[26] = 2i32;
            a_nwn[27] = 3i32;
            a_nwn[28] = 4i32;
            a_nwn[29] = 1i32;
            a_nwn[30] = 2i32;
            a_nwn[31] = 3i32;
            let mut a_nc21: Vec<i32> = vec![0i32; 2048];
            a_nc21[0] = 4i32;
            a_nc21[1] = 1i32;
            a_nc21[2] = 2i32;
            a_nc21[3] = 3i32;
            a_nc21[4] = 4i32;
            a_nc21[5] = 1i32;
            a_nc21[6] = 2i32;
            a_nc21[7] = 3i32;
            a_nc21[8] = 4i32;
            a_nc21[9] = 1i32;
            a_nc21[10] = 2i32;
            a_nc21[11] = 3i32;
            a_nc21[12] = 4i32;
            a_nc21[13] = 1i32;
            a_nc21[14] = 2i32;
            a_nc21[15] = 3i32;
            a_nc21[16] = 4i32;
            a_nc21[17] = 1i32;
            a_nc21[18] = 2i32;
            a_nc21[19] = 3i32;
            a_nc21[20] = 4i32;
            a_nc21[21] = 1i32;
            a_nc21[22] = 2i32;
            a_nc21[23] = 3i32;
            a_nc21[24] = 4i32;
            a_nc21[25] = 1i32;
            a_nc21[26] = 2i32;
            a_nc21[27] = 3i32;
            a_nc21[28] = 4i32;
            a_nc21[29] = 1i32;
            a_nc21[30] = 2i32;
            a_nc21[31] = 3i32;
            let mut a_nc2n: Vec<i32> = vec![0i32; 2048];
            a_nc2n[0] = 4i32;
            a_nc2n[1] = 1i32;
            a_nc2n[2] = 2i32;
            a_nc2n[3] = 3i32;
            a_nc2n[4] = 4i32;
            a_nc2n[5] = 1i32;
            a_nc2n[6] = 2i32;
            a_nc2n[7] = 3i32;
            a_nc2n[8] = 4i32;
            a_nc2n[9] = 1i32;
            a_nc2n[10] = 2i32;
            a_nc2n[11] = 3i32;
            a_nc2n[12] = 4i32;
            a_nc2n[13] = 1i32;
            a_nc2n[14] = 2i32;
            a_nc2n[15] = 3i32;
            a_nc2n[16] = 4i32;
            a_nc2n[17] = 1i32;
            a_nc2n[18] = 2i32;
            a_nc2n[19] = 3i32;
            a_nc2n[20] = 4i32;
            a_nc2n[21] = 1i32;
            a_nc2n[22] = 2i32;
            a_nc2n[23] = 3i32;
            a_nc2n[24] = 4i32;
            a_nc2n[25] = 1i32;
            a_nc2n[26] = 2i32;
            a_nc2n[27] = 3i32;
            a_nc2n[28] = 4i32;
            a_nc2n[29] = 1i32;
            a_nc2n[30] = 2i32;
            a_nc2n[31] = 3i32;
            let mut a_nc1: Vec<i32> = vec![0i32; 2048];
            a_nc1[0] = 4i32;
            a_nc1[1] = 1i32;
            a_nc1[2] = 2i32;
            a_nc1[3] = 3i32;
            a_nc1[4] = 4i32;
            a_nc1[5] = 1i32;
            a_nc1[6] = 2i32;
            a_nc1[7] = 3i32;
            a_nc1[8] = 4i32;
            a_nc1[9] = 1i32;
            a_nc1[10] = 2i32;
            a_nc1[11] = 3i32;
            a_nc1[12] = 4i32;
            a_nc1[13] = 1i32;
            a_nc1[14] = 2i32;
            a_nc1[15] = 3i32;
            a_nc1[16] = 4i32;
            a_nc1[17] = 1i32;
            a_nc1[18] = 2i32;
            a_nc1[19] = 3i32;
            a_nc1[20] = 4i32;
            a_nc1[21] = 1i32;
            a_nc1[22] = 2i32;
            a_nc1[23] = 3i32;
            a_nc1[24] = 4i32;
            a_nc1[25] = 1i32;
            a_nc1[26] = 2i32;
            a_nc1[27] = 3i32;
            a_nc1[28] = 4i32;
            a_nc1[29] = 1i32;
            a_nc1[30] = 2i32;
            a_nc1[31] = 3i32;
            let mut a_ncn: Vec<i32> = vec![0i32; 2048];
            a_ncn[0] = 4i32;
            a_ncn[1] = 1i32;
            a_ncn[2] = 2i32;
            a_ncn[3] = 3i32;
            a_ncn[4] = 4i32;
            a_ncn[5] = 1i32;
            a_ncn[6] = 2i32;
            a_ncn[7] = 3i32;
            a_ncn[8] = 4i32;
            a_ncn[9] = 1i32;
            a_ncn[10] = 2i32;
            a_ncn[11] = 3i32;
            a_ncn[12] = 4i32;
            a_ncn[13] = 1i32;
            a_ncn[14] = 2i32;
            a_ncn[15] = 3i32;
            a_ncn[16] = 4i32;
            a_ncn[17] = 1i32;
            a_ncn[18] = 2i32;
            a_ncn[19] = 3i32;
            a_ncn[20] = 4i32;
            a_ncn[21] = 1i32;
            a_ncn[22] = 2i32;
            a_ncn[23] = 3i32;
            a_ncn[24] = 4i32;
            a_ncn[25] = 1i32;
            a_ncn[26] = 2i32;
            a_ncn[27] = 3i32;
            a_ncn[28] = 4i32;
            a_ncn[29] = 1i32;
            a_ncn[30] = 2i32;
            a_ncn[31] = 3i32;
            let mut a_ndn: Vec<i32> = vec![0i32; 2048];
            a_ndn[0] = 4i32;
            a_ndn[1] = 1i32;
            a_ndn[2] = 2i32;
            a_ndn[3] = 3i32;
            a_ndn[4] = 4i32;
            a_ndn[5] = 1i32;
            a_ndn[6] = 2i32;
            a_ndn[7] = 3i32;
            a_ndn[8] = 4i32;
            a_ndn[9] = 1i32;
            a_ndn[10] = 2i32;
            a_ndn[11] = 3i32;
            a_ndn[12] = 4i32;
            a_ndn[13] = 1i32;
            a_ndn[14] = 2i32;
            a_ndn[15] = 3i32;
            a_ndn[16] = 4i32;
            a_ndn[17] = 1i32;
            a_ndn[18] = 2i32;
            a_ndn[19] = 3i32;
            a_ndn[20] = 4i32;
            a_ndn[21] = 1i32;
            a_ndn[22] = 2i32;
            a_ndn[23] = 3i32;
            a_ndn[24] = 4i32;
            a_ndn[25] = 1i32;
            a_ndn[26] = 2i32;
            a_ndn[27] = 3i32;
            a_ndn[28] = 4i32;
            a_ndn[29] = 1i32;
            a_ndn[30] = 2i32;
            a_ndn[31] = 3i32;
            mbplot(&mut ctx, &a_nw1, &a_nd1, &a_nwn, &a_nc21, &a_nc2n, &a_nc1, &a_ncn, &a_ndn);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.mboxc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   MBOXC({:4})={:08X}\n", w, v as u32));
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
            ctx.mboxc = etch_f77_rt::WordBuf::new(2048);
            ctx.mboxc.set_i32(1, 4);
            ctx.mboxc.set_i32(2, 1);
            ctx.mboxc.set_i32(3, 2);
            ctx.mboxc.set_i32(4, 3);
            ctx.mboxc.set_i32(5, 4);
            ctx.mboxc.set_i32(6, 1);
            ctx.mboxc.set_i32(7, 2);
            ctx.mboxc.set_i32(8, 3);
            ctx.mboxc.set_i32(9, 4);
            ctx.mboxc.set_i32(10, 1);
            ctx.mboxc.set_i32(11, 2);
            ctx.mboxc.set_i32(12, 3);
            ctx.mboxc.set_i32(13, 4);
            ctx.mboxc.set_i32(14, 1);
            ctx.mboxc.set_i32(15, 2);
            ctx.mboxc.set_i32(16, 3);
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
            let mut a_nw1: Vec<i32> = vec![0i32; 2048];
            a_nw1[0] = 3i32;
            a_nw1[1] = 4i32;
            a_nw1[2] = 1i32;
            a_nw1[3] = 2i32;
            a_nw1[4] = 3i32;
            a_nw1[5] = 4i32;
            a_nw1[6] = 1i32;
            a_nw1[7] = 2i32;
            a_nw1[8] = 3i32;
            a_nw1[9] = 4i32;
            a_nw1[10] = 1i32;
            a_nw1[11] = 2i32;
            a_nw1[12] = 3i32;
            a_nw1[13] = 4i32;
            a_nw1[14] = 1i32;
            a_nw1[15] = 2i32;
            a_nw1[16] = 3i32;
            a_nw1[17] = 4i32;
            a_nw1[18] = 1i32;
            a_nw1[19] = 2i32;
            a_nw1[20] = 3i32;
            a_nw1[21] = 4i32;
            a_nw1[22] = 1i32;
            a_nw1[23] = 2i32;
            a_nw1[24] = 3i32;
            a_nw1[25] = 4i32;
            a_nw1[26] = 1i32;
            a_nw1[27] = 2i32;
            a_nw1[28] = 3i32;
            a_nw1[29] = 4i32;
            a_nw1[30] = 1i32;
            a_nw1[31] = 2i32;
            let mut a_nd1: Vec<i32> = vec![0i32; 2048];
            a_nd1[0] = 3i32;
            a_nd1[1] = 4i32;
            a_nd1[2] = 1i32;
            a_nd1[3] = 2i32;
            a_nd1[4] = 3i32;
            a_nd1[5] = 4i32;
            a_nd1[6] = 1i32;
            a_nd1[7] = 2i32;
            a_nd1[8] = 3i32;
            a_nd1[9] = 4i32;
            a_nd1[10] = 1i32;
            a_nd1[11] = 2i32;
            a_nd1[12] = 3i32;
            a_nd1[13] = 4i32;
            a_nd1[14] = 1i32;
            a_nd1[15] = 2i32;
            a_nd1[16] = 3i32;
            a_nd1[17] = 4i32;
            a_nd1[18] = 1i32;
            a_nd1[19] = 2i32;
            a_nd1[20] = 3i32;
            a_nd1[21] = 4i32;
            a_nd1[22] = 1i32;
            a_nd1[23] = 2i32;
            a_nd1[24] = 3i32;
            a_nd1[25] = 4i32;
            a_nd1[26] = 1i32;
            a_nd1[27] = 2i32;
            a_nd1[28] = 3i32;
            a_nd1[29] = 4i32;
            a_nd1[30] = 1i32;
            a_nd1[31] = 2i32;
            let mut a_nwn: Vec<i32> = vec![0i32; 2048];
            a_nwn[0] = 3i32;
            a_nwn[1] = 4i32;
            a_nwn[2] = 1i32;
            a_nwn[3] = 2i32;
            a_nwn[4] = 3i32;
            a_nwn[5] = 4i32;
            a_nwn[6] = 1i32;
            a_nwn[7] = 2i32;
            a_nwn[8] = 3i32;
            a_nwn[9] = 4i32;
            a_nwn[10] = 1i32;
            a_nwn[11] = 2i32;
            a_nwn[12] = 3i32;
            a_nwn[13] = 4i32;
            a_nwn[14] = 1i32;
            a_nwn[15] = 2i32;
            a_nwn[16] = 3i32;
            a_nwn[17] = 4i32;
            a_nwn[18] = 1i32;
            a_nwn[19] = 2i32;
            a_nwn[20] = 3i32;
            a_nwn[21] = 4i32;
            a_nwn[22] = 1i32;
            a_nwn[23] = 2i32;
            a_nwn[24] = 3i32;
            a_nwn[25] = 4i32;
            a_nwn[26] = 1i32;
            a_nwn[27] = 2i32;
            a_nwn[28] = 3i32;
            a_nwn[29] = 4i32;
            a_nwn[30] = 1i32;
            a_nwn[31] = 2i32;
            let mut a_nc21: Vec<i32> = vec![0i32; 2048];
            a_nc21[0] = 3i32;
            a_nc21[1] = 4i32;
            a_nc21[2] = 1i32;
            a_nc21[3] = 2i32;
            a_nc21[4] = 3i32;
            a_nc21[5] = 4i32;
            a_nc21[6] = 1i32;
            a_nc21[7] = 2i32;
            a_nc21[8] = 3i32;
            a_nc21[9] = 4i32;
            a_nc21[10] = 1i32;
            a_nc21[11] = 2i32;
            a_nc21[12] = 3i32;
            a_nc21[13] = 4i32;
            a_nc21[14] = 1i32;
            a_nc21[15] = 2i32;
            a_nc21[16] = 3i32;
            a_nc21[17] = 4i32;
            a_nc21[18] = 1i32;
            a_nc21[19] = 2i32;
            a_nc21[20] = 3i32;
            a_nc21[21] = 4i32;
            a_nc21[22] = 1i32;
            a_nc21[23] = 2i32;
            a_nc21[24] = 3i32;
            a_nc21[25] = 4i32;
            a_nc21[26] = 1i32;
            a_nc21[27] = 2i32;
            a_nc21[28] = 3i32;
            a_nc21[29] = 4i32;
            a_nc21[30] = 1i32;
            a_nc21[31] = 2i32;
            let mut a_nc2n: Vec<i32> = vec![0i32; 2048];
            a_nc2n[0] = 3i32;
            a_nc2n[1] = 4i32;
            a_nc2n[2] = 1i32;
            a_nc2n[3] = 2i32;
            a_nc2n[4] = 3i32;
            a_nc2n[5] = 4i32;
            a_nc2n[6] = 1i32;
            a_nc2n[7] = 2i32;
            a_nc2n[8] = 3i32;
            a_nc2n[9] = 4i32;
            a_nc2n[10] = 1i32;
            a_nc2n[11] = 2i32;
            a_nc2n[12] = 3i32;
            a_nc2n[13] = 4i32;
            a_nc2n[14] = 1i32;
            a_nc2n[15] = 2i32;
            a_nc2n[16] = 3i32;
            a_nc2n[17] = 4i32;
            a_nc2n[18] = 1i32;
            a_nc2n[19] = 2i32;
            a_nc2n[20] = 3i32;
            a_nc2n[21] = 4i32;
            a_nc2n[22] = 1i32;
            a_nc2n[23] = 2i32;
            a_nc2n[24] = 3i32;
            a_nc2n[25] = 4i32;
            a_nc2n[26] = 1i32;
            a_nc2n[27] = 2i32;
            a_nc2n[28] = 3i32;
            a_nc2n[29] = 4i32;
            a_nc2n[30] = 1i32;
            a_nc2n[31] = 2i32;
            let mut a_nc1: Vec<i32> = vec![0i32; 2048];
            a_nc1[0] = 3i32;
            a_nc1[1] = 4i32;
            a_nc1[2] = 1i32;
            a_nc1[3] = 2i32;
            a_nc1[4] = 3i32;
            a_nc1[5] = 4i32;
            a_nc1[6] = 1i32;
            a_nc1[7] = 2i32;
            a_nc1[8] = 3i32;
            a_nc1[9] = 4i32;
            a_nc1[10] = 1i32;
            a_nc1[11] = 2i32;
            a_nc1[12] = 3i32;
            a_nc1[13] = 4i32;
            a_nc1[14] = 1i32;
            a_nc1[15] = 2i32;
            a_nc1[16] = 3i32;
            a_nc1[17] = 4i32;
            a_nc1[18] = 1i32;
            a_nc1[19] = 2i32;
            a_nc1[20] = 3i32;
            a_nc1[21] = 4i32;
            a_nc1[22] = 1i32;
            a_nc1[23] = 2i32;
            a_nc1[24] = 3i32;
            a_nc1[25] = 4i32;
            a_nc1[26] = 1i32;
            a_nc1[27] = 2i32;
            a_nc1[28] = 3i32;
            a_nc1[29] = 4i32;
            a_nc1[30] = 1i32;
            a_nc1[31] = 2i32;
            let mut a_ncn: Vec<i32> = vec![0i32; 2048];
            a_ncn[0] = 3i32;
            a_ncn[1] = 4i32;
            a_ncn[2] = 1i32;
            a_ncn[3] = 2i32;
            a_ncn[4] = 3i32;
            a_ncn[5] = 4i32;
            a_ncn[6] = 1i32;
            a_ncn[7] = 2i32;
            a_ncn[8] = 3i32;
            a_ncn[9] = 4i32;
            a_ncn[10] = 1i32;
            a_ncn[11] = 2i32;
            a_ncn[12] = 3i32;
            a_ncn[13] = 4i32;
            a_ncn[14] = 1i32;
            a_ncn[15] = 2i32;
            a_ncn[16] = 3i32;
            a_ncn[17] = 4i32;
            a_ncn[18] = 1i32;
            a_ncn[19] = 2i32;
            a_ncn[20] = 3i32;
            a_ncn[21] = 4i32;
            a_ncn[22] = 1i32;
            a_ncn[23] = 2i32;
            a_ncn[24] = 3i32;
            a_ncn[25] = 4i32;
            a_ncn[26] = 1i32;
            a_ncn[27] = 2i32;
            a_ncn[28] = 3i32;
            a_ncn[29] = 4i32;
            a_ncn[30] = 1i32;
            a_ncn[31] = 2i32;
            let mut a_ndn: Vec<i32> = vec![0i32; 2048];
            a_ndn[0] = 3i32;
            a_ndn[1] = 4i32;
            a_ndn[2] = 1i32;
            a_ndn[3] = 2i32;
            a_ndn[4] = 3i32;
            a_ndn[5] = 4i32;
            a_ndn[6] = 1i32;
            a_ndn[7] = 2i32;
            a_ndn[8] = 3i32;
            a_ndn[9] = 4i32;
            a_ndn[10] = 1i32;
            a_ndn[11] = 2i32;
            a_ndn[12] = 3i32;
            a_ndn[13] = 4i32;
            a_ndn[14] = 1i32;
            a_ndn[15] = 2i32;
            a_ndn[16] = 3i32;
            a_ndn[17] = 4i32;
            a_ndn[18] = 1i32;
            a_ndn[19] = 2i32;
            a_ndn[20] = 3i32;
            a_ndn[21] = 4i32;
            a_ndn[22] = 1i32;
            a_ndn[23] = 2i32;
            a_ndn[24] = 3i32;
            a_ndn[25] = 4i32;
            a_ndn[26] = 1i32;
            a_ndn[27] = 2i32;
            a_ndn[28] = 3i32;
            a_ndn[29] = 4i32;
            a_ndn[30] = 1i32;
            a_ndn[31] = 2i32;
            mbplot(&mut ctx, &a_nw1, &a_nd1, &a_nwn, &a_nc21, &a_nc2n, &a_nc1, &a_ncn, &a_ndn);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.mboxc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   MBOXC({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/mbplot.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
