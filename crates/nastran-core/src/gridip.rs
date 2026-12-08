//! Port of `vendor/nastran95/mis/gridip.f` (`SUBROUTINE GRIDIP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE GRIDIP`.
pub fn gridip(ctx: &mut crate::commons::Context, grid: &mut i32, seqss: i32, len: i32, ipset: &mut [i32], cset: &mut [i32], no: &mut i32, z: &mut [i32], lloc: &mut i32) {
    let mut i: i32 = 0i32;
    let mut icode: i32 = 0i32;
    let mut istart: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut kk: i32 = 0i32;
    let mut loc: i32 = 0i32;
    let mut mask26: i32 = 0i32;
    let mut nent: i32 = 0i32;
    let mut noapp: i32 = 0i32;
    let mut posno: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                ctx.cmbfnd.set_i32(3, 0);
                nent = len/3;
                // SEARCH FOR THE GRID ID IN THE EQSS
                // NOTE --- FOR RAPID LOCATION OF ALL IP FOR A GIVEN GRID,
                // THE COMPONENT WORD OF THE EQSS HAS HAD ITS FIRST
                // SIX BITS PACKED WITH A CODE-  THE FIRST THREE
                // BITS GIVE THE NUMBER OF THE IP AND THE SECOND
                // THREE THE TOTAL NO. OF IP.  E.G. 011101 MEANS
                // THE CURRENT IP IS THE THIRD OF FIVE FOR THIS
                // GRID ID.
                match crate::bisloc::bisloc((*grid), &z[etch_f77_rt::f_idx(seqss)..], 3, nent, &mut loc) {
                    1 => { __label = 30; continue 'dispatch; }
                    _ => {}
                }
                k = seqss + loc - 1;
                icode = etch_f77_rt::rshift(z[etch_f77_rt::f_idx(k+2)], 26);
                // ICODE CONTAINS SIX BIT CODE
                posno = icode/8;
                noapp = icode - 8*posno;
                // POSNO IS THE POSITION NUMBER OF THE GRID WE HAVE FOUND,
                // NOAPP IS THE TOTAL NUMBER OF APPEARANCES OF THAT GRID.
                if noapp == 0 {
                    posno = 1;
                }
                if noapp == 0 {
                    noapp = 1;
                }
                istart = k - 3*(posno-1);
                (*lloc) = istart;
                // PICK UP RIGHT 26 BITS BY MASK26 FOR CSET(I), INSTEAD OF R/LSHIFT
                mask26 = crate::maskn::maskn(ctx, 26, 0);
                i = 1;
                let __do_end_56 = noapp;
                let __do_step_56 = 1;
                while (__do_step_56 > 0 && i <= __do_end_56) || (__do_step_56 < 0 && i >= __do_end_56) {
                    kk = istart + 3*(i-1);
                    ipset[etch_f77_rt::f_idx(i)] = z[etch_f77_rt::f_idx(kk+1)];
                    cset[etch_f77_rt::f_idx(i)] = etch_f77_rt::orf(z[etch_f77_rt::f_idx(kk+2)], mask26);
                    i = i + __do_step_56;
                }
                (*no) = noapp;
                __label = 40;
                continue 'dispatch;
            }
            30 => {
                ctx.cmbfnd.set_i32(3, 1);
                __label = 40;
            }
            40 => {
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
    fn gridip_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cmbfnd = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.cmbfnd.set_i32(1, 2);
            ctx.cmbfnd.set_i32(2, 3);
            ctx.cmbfnd.set_i32(3, 4);
            ctx.cmbfnd.set_i32(4, 1);
            ctx.cmbfnd.set_i32(5, 2);
            ctx.cmbfnd.set_i32(6, 3);
            ctx.cmbfnd.set_i32(7, 4);
            ctx.cmbfnd.set_i32(8, 1);
            ctx.cmbfnd.set_i32(9, 2);
            ctx.cmbfnd.set_i32(10, 3);
            ctx.cmbfnd.set_i32(11, 4);
            ctx.cmbfnd.set_i32(12, 1);
            ctx.cmbfnd.set_i32(13, 2);
            ctx.cmbfnd.set_i32(14, 3);
            ctx.cmbfnd.set_i32(15, 4);
            ctx.cmbfnd.set_i32(16, 1);
            let mut a_grid: i32 = 1i32;
            let mut a_seqss: i32 = 1i32;
            let mut a_len: i32 = 4i32;
            let mut a_ipset: Vec<i32> = vec![1i32; 2048];
            a_ipset[0] = 1i32;
            a_ipset[1] = 2i32;
            a_ipset[2] = 3i32;
            a_ipset[3] = 4i32;
            a_ipset[4] = 1i32;
            a_ipset[5] = 2i32;
            a_ipset[6] = 3i32;
            a_ipset[7] = 4i32;
            a_ipset[8] = 1i32;
            a_ipset[9] = 2i32;
            a_ipset[10] = 3i32;
            a_ipset[11] = 4i32;
            a_ipset[12] = 1i32;
            a_ipset[13] = 2i32;
            a_ipset[14] = 3i32;
            a_ipset[15] = 4i32;
            a_ipset[16] = 1i32;
            a_ipset[17] = 2i32;
            a_ipset[18] = 3i32;
            a_ipset[19] = 4i32;
            a_ipset[20] = 1i32;
            a_ipset[21] = 2i32;
            a_ipset[22] = 3i32;
            a_ipset[23] = 4i32;
            a_ipset[24] = 1i32;
            a_ipset[25] = 2i32;
            a_ipset[26] = 3i32;
            a_ipset[27] = 4i32;
            a_ipset[28] = 1i32;
            a_ipset[29] = 2i32;
            a_ipset[30] = 3i32;
            a_ipset[31] = 4i32;
            let mut a_cset: Vec<i32> = vec![1i32; 2048];
            a_cset[0] = 1i32;
            a_cset[1] = 2i32;
            a_cset[2] = 3i32;
            a_cset[3] = 4i32;
            a_cset[4] = 1i32;
            a_cset[5] = 2i32;
            a_cset[6] = 3i32;
            a_cset[7] = 4i32;
            a_cset[8] = 1i32;
            a_cset[9] = 2i32;
            a_cset[10] = 3i32;
            a_cset[11] = 4i32;
            a_cset[12] = 1i32;
            a_cset[13] = 2i32;
            a_cset[14] = 3i32;
            a_cset[15] = 4i32;
            a_cset[16] = 1i32;
            a_cset[17] = 2i32;
            a_cset[18] = 3i32;
            a_cset[19] = 4i32;
            a_cset[20] = 1i32;
            a_cset[21] = 2i32;
            a_cset[22] = 3i32;
            a_cset[23] = 4i32;
            a_cset[24] = 1i32;
            a_cset[25] = 2i32;
            a_cset[26] = 3i32;
            a_cset[27] = 4i32;
            a_cset[28] = 1i32;
            a_cset[29] = 2i32;
            a_cset[30] = 3i32;
            a_cset[31] = 4i32;
            let mut a_no: i32 = 4i32;
            let mut a_z: Vec<i32> = vec![1i32; 2048];
            a_z[0] = 1i32;
            a_z[1] = 2i32;
            a_z[2] = 3i32;
            a_z[3] = 4i32;
            a_z[4] = 1i32;
            a_z[5] = 2i32;
            a_z[6] = 3i32;
            a_z[7] = 4i32;
            a_z[8] = 1i32;
            a_z[9] = 2i32;
            a_z[10] = 3i32;
            a_z[11] = 4i32;
            a_z[12] = 1i32;
            a_z[13] = 2i32;
            a_z[14] = 3i32;
            a_z[15] = 4i32;
            a_z[16] = 1i32;
            a_z[17] = 2i32;
            a_z[18] = 3i32;
            a_z[19] = 4i32;
            a_z[20] = 1i32;
            a_z[21] = 2i32;
            a_z[22] = 3i32;
            a_z[23] = 4i32;
            a_z[24] = 1i32;
            a_z[25] = 2i32;
            a_z[26] = 3i32;
            a_z[27] = 4i32;
            a_z[28] = 1i32;
            a_z[29] = 2i32;
            a_z[30] = 3i32;
            a_z[31] = 4i32;
            let mut a_lloc: i32 = 4i32;
            gridip(&mut ctx, &mut a_grid, a_seqss, a_len, &mut a_ipset, &mut a_cset, &mut a_no, &mut a_z, &mut a_lloc);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("    GRID({:4})={:08X}\n", 1, a_grid as u32));
            for (idx0, &val) in a_ipset.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   IPSET({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_cset.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    CSET({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("      NO({:4})={:08X}\n", 1, a_no as u32));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    LLOC({:4})={:08X}\n", 1, a_lloc as u32));
            for w in 1..=2048i32 {
                let v = ctx.cmbfnd.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CMBFND({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cmbfnd = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.cmbfnd.set_i32(1, 1);
            ctx.cmbfnd.set_i32(2, 2);
            ctx.cmbfnd.set_i32(3, 3);
            ctx.cmbfnd.set_i32(4, 4);
            ctx.cmbfnd.set_i32(5, 1);
            ctx.cmbfnd.set_i32(6, 2);
            ctx.cmbfnd.set_i32(7, 3);
            ctx.cmbfnd.set_i32(8, 4);
            ctx.cmbfnd.set_i32(9, 1);
            ctx.cmbfnd.set_i32(10, 2);
            ctx.cmbfnd.set_i32(11, 3);
            ctx.cmbfnd.set_i32(12, 4);
            ctx.cmbfnd.set_i32(13, 1);
            ctx.cmbfnd.set_i32(14, 2);
            ctx.cmbfnd.set_i32(15, 3);
            ctx.cmbfnd.set_i32(16, 4);
            let mut a_grid: i32 = 4i32;
            let mut a_seqss: i32 = 1i32;
            let mut a_len: i32 = 3i32;
            let mut a_ipset: Vec<i32> = vec![1i32; 2048];
            a_ipset[0] = 4i32;
            a_ipset[1] = 1i32;
            a_ipset[2] = 2i32;
            a_ipset[3] = 3i32;
            a_ipset[4] = 4i32;
            a_ipset[5] = 1i32;
            a_ipset[6] = 2i32;
            a_ipset[7] = 3i32;
            a_ipset[8] = 4i32;
            a_ipset[9] = 1i32;
            a_ipset[10] = 2i32;
            a_ipset[11] = 3i32;
            a_ipset[12] = 4i32;
            a_ipset[13] = 1i32;
            a_ipset[14] = 2i32;
            a_ipset[15] = 3i32;
            a_ipset[16] = 4i32;
            a_ipset[17] = 1i32;
            a_ipset[18] = 2i32;
            a_ipset[19] = 3i32;
            a_ipset[20] = 4i32;
            a_ipset[21] = 1i32;
            a_ipset[22] = 2i32;
            a_ipset[23] = 3i32;
            a_ipset[24] = 4i32;
            a_ipset[25] = 1i32;
            a_ipset[26] = 2i32;
            a_ipset[27] = 3i32;
            a_ipset[28] = 4i32;
            a_ipset[29] = 1i32;
            a_ipset[30] = 2i32;
            a_ipset[31] = 3i32;
            let mut a_cset: Vec<i32> = vec![1i32; 2048];
            a_cset[0] = 4i32;
            a_cset[1] = 1i32;
            a_cset[2] = 2i32;
            a_cset[3] = 3i32;
            a_cset[4] = 4i32;
            a_cset[5] = 1i32;
            a_cset[6] = 2i32;
            a_cset[7] = 3i32;
            a_cset[8] = 4i32;
            a_cset[9] = 1i32;
            a_cset[10] = 2i32;
            a_cset[11] = 3i32;
            a_cset[12] = 4i32;
            a_cset[13] = 1i32;
            a_cset[14] = 2i32;
            a_cset[15] = 3i32;
            a_cset[16] = 4i32;
            a_cset[17] = 1i32;
            a_cset[18] = 2i32;
            a_cset[19] = 3i32;
            a_cset[20] = 4i32;
            a_cset[21] = 1i32;
            a_cset[22] = 2i32;
            a_cset[23] = 3i32;
            a_cset[24] = 4i32;
            a_cset[25] = 1i32;
            a_cset[26] = 2i32;
            a_cset[27] = 3i32;
            a_cset[28] = 4i32;
            a_cset[29] = 1i32;
            a_cset[30] = 2i32;
            a_cset[31] = 3i32;
            let mut a_no: i32 = 1i32;
            let mut a_z: Vec<i32> = vec![1i32; 2048];
            a_z[0] = 4i32;
            a_z[1] = 1i32;
            a_z[2] = 2i32;
            a_z[3] = 3i32;
            a_z[4] = 4i32;
            a_z[5] = 1i32;
            a_z[6] = 2i32;
            a_z[7] = 3i32;
            a_z[8] = 4i32;
            a_z[9] = 1i32;
            a_z[10] = 2i32;
            a_z[11] = 3i32;
            a_z[12] = 4i32;
            a_z[13] = 1i32;
            a_z[14] = 2i32;
            a_z[15] = 3i32;
            a_z[16] = 4i32;
            a_z[17] = 1i32;
            a_z[18] = 2i32;
            a_z[19] = 3i32;
            a_z[20] = 4i32;
            a_z[21] = 1i32;
            a_z[22] = 2i32;
            a_z[23] = 3i32;
            a_z[24] = 4i32;
            a_z[25] = 1i32;
            a_z[26] = 2i32;
            a_z[27] = 3i32;
            a_z[28] = 4i32;
            a_z[29] = 1i32;
            a_z[30] = 2i32;
            a_z[31] = 3i32;
            let mut a_lloc: i32 = 1i32;
            gridip(&mut ctx, &mut a_grid, a_seqss, a_len, &mut a_ipset, &mut a_cset, &mut a_no, &mut a_z, &mut a_lloc);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("    GRID({:4})={:08X}\n", 1, a_grid as u32));
            for (idx0, &val) in a_ipset.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   IPSET({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_cset.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    CSET({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("      NO({:4})={:08X}\n", 1, a_no as u32));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    LLOC({:4})={:08X}\n", 1, a_lloc as u32));
            for w in 1..=2048i32 {
                let v = ctx.cmbfnd.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CMBFND({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cmbfnd = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.cmbfnd.set_i32(1, 4);
            ctx.cmbfnd.set_i32(2, 1);
            ctx.cmbfnd.set_i32(3, 2);
            ctx.cmbfnd.set_i32(4, 3);
            ctx.cmbfnd.set_i32(5, 4);
            ctx.cmbfnd.set_i32(6, 1);
            ctx.cmbfnd.set_i32(7, 2);
            ctx.cmbfnd.set_i32(8, 3);
            ctx.cmbfnd.set_i32(9, 4);
            ctx.cmbfnd.set_i32(10, 1);
            ctx.cmbfnd.set_i32(11, 2);
            ctx.cmbfnd.set_i32(12, 3);
            ctx.cmbfnd.set_i32(13, 4);
            ctx.cmbfnd.set_i32(14, 1);
            ctx.cmbfnd.set_i32(15, 2);
            ctx.cmbfnd.set_i32(16, 3);
            let mut a_grid: i32 = 6i32;
            let mut a_seqss: i32 = 2i32;
            let mut a_len: i32 = 6i32;
            let mut a_ipset: Vec<i32> = vec![1i32; 2048];
            a_ipset[0] = 3i32;
            a_ipset[1] = 4i32;
            a_ipset[2] = 1i32;
            a_ipset[3] = 2i32;
            a_ipset[4] = 3i32;
            a_ipset[5] = 4i32;
            a_ipset[6] = 1i32;
            a_ipset[7] = 2i32;
            a_ipset[8] = 3i32;
            a_ipset[9] = 4i32;
            a_ipset[10] = 1i32;
            a_ipset[11] = 2i32;
            a_ipset[12] = 3i32;
            a_ipset[13] = 4i32;
            a_ipset[14] = 1i32;
            a_ipset[15] = 2i32;
            a_ipset[16] = 3i32;
            a_ipset[17] = 4i32;
            a_ipset[18] = 1i32;
            a_ipset[19] = 2i32;
            a_ipset[20] = 3i32;
            a_ipset[21] = 4i32;
            a_ipset[22] = 1i32;
            a_ipset[23] = 2i32;
            a_ipset[24] = 3i32;
            a_ipset[25] = 4i32;
            a_ipset[26] = 1i32;
            a_ipset[27] = 2i32;
            a_ipset[28] = 3i32;
            a_ipset[29] = 4i32;
            a_ipset[30] = 1i32;
            a_ipset[31] = 2i32;
            let mut a_cset: Vec<i32> = vec![1i32; 2048];
            a_cset[0] = 3i32;
            a_cset[1] = 4i32;
            a_cset[2] = 1i32;
            a_cset[3] = 2i32;
            a_cset[4] = 3i32;
            a_cset[5] = 4i32;
            a_cset[6] = 1i32;
            a_cset[7] = 2i32;
            a_cset[8] = 3i32;
            a_cset[9] = 4i32;
            a_cset[10] = 1i32;
            a_cset[11] = 2i32;
            a_cset[12] = 3i32;
            a_cset[13] = 4i32;
            a_cset[14] = 1i32;
            a_cset[15] = 2i32;
            a_cset[16] = 3i32;
            a_cset[17] = 4i32;
            a_cset[18] = 1i32;
            a_cset[19] = 2i32;
            a_cset[20] = 3i32;
            a_cset[21] = 4i32;
            a_cset[22] = 1i32;
            a_cset[23] = 2i32;
            a_cset[24] = 3i32;
            a_cset[25] = 4i32;
            a_cset[26] = 1i32;
            a_cset[27] = 2i32;
            a_cset[28] = 3i32;
            a_cset[29] = 4i32;
            a_cset[30] = 1i32;
            a_cset[31] = 2i32;
            let mut a_no: i32 = 2i32;
            let mut a_z: Vec<i32> = vec![1i32; 2048];
            a_z[0] = 3i32;
            a_z[1] = 4i32;
            a_z[2] = 1i32;
            a_z[3] = 2i32;
            a_z[4] = 3i32;
            a_z[5] = 4i32;
            a_z[6] = 1i32;
            a_z[7] = 2i32;
            a_z[8] = 3i32;
            a_z[9] = 4i32;
            a_z[10] = 1i32;
            a_z[11] = 2i32;
            a_z[12] = 3i32;
            a_z[13] = 4i32;
            a_z[14] = 1i32;
            a_z[15] = 2i32;
            a_z[16] = 3i32;
            a_z[17] = 4i32;
            a_z[18] = 1i32;
            a_z[19] = 2i32;
            a_z[20] = 3i32;
            a_z[21] = 4i32;
            a_z[22] = 1i32;
            a_z[23] = 2i32;
            a_z[24] = 3i32;
            a_z[25] = 4i32;
            a_z[26] = 1i32;
            a_z[27] = 2i32;
            a_z[28] = 3i32;
            a_z[29] = 4i32;
            a_z[30] = 1i32;
            a_z[31] = 2i32;
            let mut a_lloc: i32 = 3i32;
            gridip(&mut ctx, &mut a_grid, a_seqss, a_len, &mut a_ipset, &mut a_cset, &mut a_no, &mut a_z, &mut a_lloc);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("    GRID({:4})={:08X}\n", 1, a_grid as u32));
            for (idx0, &val) in a_ipset.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   IPSET({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_cset.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    CSET({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("      NO({:4})={:08X}\n", 1, a_no as u32));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    LLOC({:4})={:08X}\n", 1, a_lloc as u32));
            for w in 1..=2048i32 {
                let v = ctx.cmbfnd.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CMBFND({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/gridip.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
