//! Port of `vendor/nastran95/mis/allmat.f` (`SUBROUTINE ALLMAT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALLMAT`.
pub fn allmat(a: &mut [etch_f77_rt::Complex32], lambda: &mut [etch_f77_rt::Complex32], h: &mut [etch_f77_rt::Complex32], hl: &mut [etch_f77_rt::Complex32], vect: &mut [etch_f77_rt::Complex32], mult: &mut [etch_f77_rt::Complex32], inth: &mut [bool], int: &mut [i32], m: i32, ncal: &mut i32, iopt1: i32) {
    let mut abig: f32 = 0.0f32;
    let mut abssq: f32 = 0.0f32;
    let mut aid: f32 = 0.0f32;
    let mut ain: f32 = 0.0f32;
    let mut ard: f32 = 0.0f32;
    let mut arn: f32 = 0.0f32;
    let mut big: f32 = 0.0f32;
    let mut cos: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut eps: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut icount: i32 = 0i32;
    let mut im1: i32 = 0i32;
    let mut index: i32 = 0i32;
    let mut inter: i32 = 0i32;
    let mut ip1: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut mn1: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut n1i: i32 = 0i32;
    let mut ni1: i32 = 0i32;
    let mut nm1: i32 = 0i32;
    let mut nm2: i32 = 0i32;
    let mut nvec: i32 = 0i32;
    let mut r: i32 = 0i32;
    let mut rho: f32 = 0.0f32;
    let mut rp1: i32 = 0i32;
    let mut rp2: i32 = 0i32;
    let mut shift: [etch_f77_rt::Complex32; 3] = [etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 3];
    let mut sin: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut sum: f32 = 0.0f32;
    let mut te: f32 = 0.0f32;
    let mut tem: f32 = 0.0f32;
    let mut temp: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut temp1: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut temp2: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut term1: f32 = 0.0f32;
    let mut term2: f32 = 0.0f32;
    let mut term3: f32 = 0.0f32;
    let mut twice: bool = false;
    let mut __do_end_19: i32 = 0;
    let mut __do_step_19: i32 = 1;
    let mut __do_end_24: i32 = 0;
    let mut __do_step_24: i32 = 1;
    let mut __do_end_115: i32 = 0;
    let mut __do_step_115: i32 = 1;
    let mut __do_end_149: i32 = 0;
    let mut __do_step_149: i32 = 1;
    let mut __do_end_154: i32 = 0;
    let mut __do_step_154: i32 = 1;
    let mut __do_end_187: i32 = 0;
    let mut __do_step_187: i32 = 1;
    let mut __do_end_208: i32 = 0;
    let mut __do_step_208: i32 = 1;
    let mut __do_end_210: i32 = 0;
    let mut __do_step_210: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                nvec = (*ncal);
                n = m;
                (*ncal) = n;
                if n != 1 {
                    __label = 1;
                    continue 'dispatch;
                }
                lambda[etch_f77_rt::f_idx(1)] = a[etch_f77_rt::f_idx2(1, 1, m)];
                a[etch_f77_rt::f_idx2(1, 1, m)] = etch_f77_rt::Complex32::from_f32((1.0) as f32);
                __label = 62;
                continue 'dispatch;
            }
            1 => {
                icount = 0;
                shift[etch_f77_rt::f_idx(1)] = etch_f77_rt::Complex32::from_f32((0.0) as f32);
                if n != 2 {
                    __label = 4;
                    continue 'dispatch;
                }
                __label = 2;
            }
            2 => {
                temp = (a[etch_f77_rt::f_idx2(1, 1, m)]+a[etch_f77_rt::f_idx2(2, 2, m)] + etch_f77_rt::f_csqrt((a[etch_f77_rt::f_idx2(1, 1, m)]+a[etch_f77_rt::f_idx2(2, 2, m)])*(a[etch_f77_rt::f_idx2(1, 1, m)]+a[etch_f77_rt::f_idx2(2, 2, m)]) - 4.0*(a[etch_f77_rt::f_idx2(2, 2, m)]*a[etch_f77_rt::f_idx2(1, 1, m)]-a[etch_f77_rt::f_idx2(2, 1, m)]*a[etch_f77_rt::f_idx2(1, 2, m)])))/2.0;
                if ((temp).re as f32) != 0.0 || etch_f77_rt::f_aimag(temp) != 0.0 {
                    __label = 3;
                    continue 'dispatch;
                }
                lambda[etch_f77_rt::f_idx(m)] = shift[etch_f77_rt::f_idx(1)];
                lambda[etch_f77_rt::f_idx(m-1)] = a[etch_f77_rt::f_idx2(1, 1, m)] + a[etch_f77_rt::f_idx2(2, 2, m)] + shift[etch_f77_rt::f_idx(1)];
                __label = 37;
                continue 'dispatch;
            }
            3 => {
                lambda[etch_f77_rt::f_idx(m)] = temp + shift[etch_f77_rt::f_idx(1)];
                lambda[etch_f77_rt::f_idx(m-1)] = (a[etch_f77_rt::f_idx2(2, 2, m)]*a[etch_f77_rt::f_idx2(1, 1, m)]-a[etch_f77_rt::f_idx2(2, 1, m)]*a[etch_f77_rt::f_idx2(1, 2, m)])/(lambda[etch_f77_rt::f_idx(m)]-shift[etch_f77_rt::f_idx(1)]) + shift[etch_f77_rt::f_idx(1)];
                __label = 37;
                continue 'dispatch;
            }
            4 => {
                // REDUCE MATRIX A TO HESSENBERG FORM
                nm2 = n - 2;
                r = 1;
                __do_end_19 = nm2;
                __do_step_19 = 1;
                if (__do_step_19 > 0 && r <= __do_end_19) || (__do_step_19 < 0 && r >= __do_end_19) {
                    __label = 1000019;
                } else {
                    __label = 2000019;
                }
            }
            1000019 => {
                rp1 = r + 1;
                rp2 = r + 2;
                abig = 0.0_f32;
                int[etch_f77_rt::f_idx(r)] = rp1;
                i = rp1;
                __do_end_24 = n;
                __do_step_24 = 1;
                if (__do_step_24 > 0 && i <= __do_end_24) || (__do_step_24 < 0 && i >= __do_end_24) {
                    __label = 1000024;
                } else {
                    __label = 2000024;
                }
            }
            1000024 => {
                abssq = (((a[etch_f77_rt::f_idx2(i, r, m)]).re as f32)).powi(2) + (etch_f77_rt::f_aimag(a[etch_f77_rt::f_idx2(i, r, m)])).powi(2);
                if abssq <= abig {
                    __label = 5;
                    continue 'dispatch;
                }
                int[etch_f77_rt::f_idx(r)] = i;
                abig = abssq;
                __label = 5;
            }
            5 => {
                i = i + __do_step_24;
                if (__do_step_24 > 0 && i <= __do_end_24) || (__do_step_24 < 0 && i >= __do_end_24) {
                    __label = 1000024;
                    continue 'dispatch;
                }
                __label = 2000024;
            }
            2000024 => {
                if abig == 0.0 {
                    __label = 15;
                    continue 'dispatch;
                }
                inter = int[etch_f77_rt::f_idx(r)];
                if inter == rp1 {
                    __label = 8;
                    continue 'dispatch;
                }
                i = r;
                let __do_end_61 = n;
                let __do_step_61 = 1;
                while (__do_step_61 > 0 && i <= __do_end_61) || (__do_step_61 < 0 && i >= __do_end_61) {
                    temp = a[etch_f77_rt::f_idx2(rp1, i, m)];
                    a[etch_f77_rt::f_idx2(rp1, i, m)] = a[etch_f77_rt::f_idx2(inter, i, m)];
                    a[etch_f77_rt::f_idx2(inter, i, m)] = temp;
                    i = i + __do_step_61;
                }
                i = 1;
                let __do_end_65 = n;
                let __do_step_65 = 1;
                while (__do_step_65 > 0 && i <= __do_end_65) || (__do_step_65 < 0 && i >= __do_end_65) {
                    temp = a[etch_f77_rt::f_idx2(i, rp1, m)];
                    a[etch_f77_rt::f_idx2(i, rp1, m)] = a[etch_f77_rt::f_idx2(i, inter, m)];
                    a[etch_f77_rt::f_idx2(i, inter, m)] = temp;
                    i = i + __do_step_65;
                }
                __label = 8;
            }
            8 => {
                i = rp2;
                let __do_end_69 = n;
                let __do_step_69 = 1;
                while (__do_step_69 > 0 && i <= __do_end_69) || (__do_step_69 < 0 && i >= __do_end_69) {
                    mult[etch_f77_rt::f_idx(i)] = a[etch_f77_rt::f_idx2(i, r, m)]/a[etch_f77_rt::f_idx2(rp1, r, m)];
                    a[etch_f77_rt::f_idx2(i, r, m)] = mult[etch_f77_rt::f_idx(i)];
                    i = i + __do_step_69;
                }
                i = 1;
                let __do_end_72 = rp1;
                let __do_step_72 = 1;
                while (__do_step_72 > 0 && i <= __do_end_72) || (__do_step_72 < 0 && i >= __do_end_72) {
                    temp = etch_f77_rt::Complex32::from_f32((0.0) as f32);
                    j = rp2;
                    let __do_end_74 = n;
                    let __do_step_74 = 1;
                    while (__do_step_74 > 0 && j <= __do_end_74) || (__do_step_74 < 0 && j >= __do_end_74) {
                        temp = temp + a[etch_f77_rt::f_idx2(i, j, m)]*mult[etch_f77_rt::f_idx(j)];
                        j = j + __do_step_74;
                    }
                    a[etch_f77_rt::f_idx2(i, rp1, m)] = a[etch_f77_rt::f_idx2(i, rp1, m)] + temp;
                    i = i + __do_step_72;
                }
                i = rp2;
                let __do_end_77 = n;
                let __do_step_77 = 1;
                while (__do_step_77 > 0 && i <= __do_end_77) || (__do_step_77 < 0 && i >= __do_end_77) {
                    temp = etch_f77_rt::Complex32::from_f32((0.0) as f32);
                    j = rp2;
                    let __do_end_79 = n;
                    let __do_step_79 = 1;
                    while (__do_step_79 > 0 && j <= __do_end_79) || (__do_step_79 < 0 && j >= __do_end_79) {
                        temp = temp + a[etch_f77_rt::f_idx2(i, j, m)]*mult[etch_f77_rt::f_idx(j)];
                        j = j + __do_step_79;
                    }
                    a[etch_f77_rt::f_idx2(i, rp1, m)] = a[etch_f77_rt::f_idx2(i, rp1, m)] + temp - mult[etch_f77_rt::f_idx(i)]*a[etch_f77_rt::f_idx2(rp1, rp1, m)];
                    i = i + __do_step_77;
                }
                i = rp2;
                let __do_end_82 = n;
                let __do_step_82 = 1;
                while (__do_step_82 > 0 && i <= __do_end_82) || (__do_step_82 < 0 && i >= __do_end_82) {
                    j = rp2;
                    let __do_end_83 = n;
                    let __do_step_83 = 1;
                    while (__do_step_83 > 0 && j <= __do_end_83) || (__do_step_83 < 0 && j >= __do_end_83) {
                        a[etch_f77_rt::f_idx2(i, j, m)] = a[etch_f77_rt::f_idx2(i, j, m)] - mult[etch_f77_rt::f_idx(i)]*a[etch_f77_rt::f_idx2(rp1, j, m)];
                        j = j + __do_step_83;
                    }
                    i = i + __do_step_82;
                }
                __label = 15;
            }
            15 => {
                r = r + __do_step_19;
                if (__do_step_19 > 0 && r <= __do_end_19) || (__do_step_19 < 0 && r >= __do_end_19) {
                    __label = 1000019;
                    continue 'dispatch;
                }
                __label = 2000019;
            }
            2000019 => {
                // CALCULATE EPSILON
                eps = 0.0_f32;
                i = 1;
                let __do_end_90 = n;
                let __do_step_90 = 1;
                while (__do_step_90 > 0 && i <= __do_end_90) || (__do_step_90 < 0 && i >= __do_end_90) {
                    eps = eps + etch_f77_rt::f_cabs(a[etch_f77_rt::f_idx2(1, i, m)]);
                    i = i + __do_step_90;
                }
                i = 2;
                let __do_end_92 = n;
                let __do_step_92 = 1;
                while (__do_step_92 > 0 && i <= __do_end_92) || (__do_step_92 < 0 && i >= __do_end_92) {
                    sum = 0.0_f32;
                    im1 = i - 1;
                    j = im1;
                    let __do_end_95 = n;
                    let __do_step_95 = 1;
                    while (__do_step_95 > 0 && j <= __do_end_95) || (__do_step_95 < 0 && j >= __do_end_95) {
                        sum = sum + etch_f77_rt::f_cabs(a[etch_f77_rt::f_idx2(i, j, m)]);
                        j = j + __do_step_95;
                    }
                    if sum > eps {
                        eps = sum;
                    }
                    i = i + __do_step_92;
                }
                eps = f32::sqrt(((n) as f32))*eps*1.0e-12_f32;
                if eps == 0.0 {
                    eps = 1.0e-12_f32;
                }
                i = 1;
                let __do_end_100 = n;
                let __do_step_100 = 1;
                while (__do_step_100 > 0 && i <= __do_end_100) || (__do_step_100 < 0 && i >= __do_end_100) {
                    j = 1;
                    let __do_end_101 = n;
                    let __do_step_101 = 1;
                    while (__do_step_101 > 0 && j <= __do_end_101) || (__do_step_101 < 0 && j >= __do_end_101) {
                        h[etch_f77_rt::f_idx2(i, j, m)] = a[etch_f77_rt::f_idx2(i, j, m)];
                        j = j + __do_step_101;
                    }
                    i = i + __do_step_100;
                }
                __label = 20;
            }
            20 => {
                if n != 1 {
                    __label = 21;
                    continue 'dispatch;
                }
                lambda[etch_f77_rt::f_idx(m)] = a[etch_f77_rt::f_idx2(1, 1, m)] + shift[etch_f77_rt::f_idx(1)];
                __label = 37;
                continue 'dispatch;
            }
            21 => {
                if n == 2 {
                    __label = 2;
                    continue 'dispatch;
                }
                __label = 22;
            }
            22 => {
                mn1 = m - n + 1;
                ard = ((a[etch_f77_rt::f_idx2(n, n, m)]).re as f32);
                aid = etch_f77_rt::f_aimag(a[etch_f77_rt::f_idx2(n, n, m)]);
                arn = ((a[etch_f77_rt::f_idx2(n, n-1, m)]).re as f32);
                ain = etch_f77_rt::f_aimag(a[etch_f77_rt::f_idx2(n, n-1, m)]);
                if ard == 0.0 && aid == 0.0 {
                    __label = 23;
                    continue 'dispatch;
                }
                term1 = f32::abs(ard*arn + aid*ain);
                term2 = f32::abs(ard*ain - aid*arn);
                term3 = ard*ard + aid*aid;
                if (term1+term2) <= 1.0e-9_f32*term3 {
                    __label = 24;
                    continue 'dispatch;
                }
                __label = 23;
            }
            23 => {
                if (f32::abs(arn)+f32::abs(ain)) >= eps {
                    __label = 25;
                    continue 'dispatch;
                }
                __label = 24;
            }
            24 => {
                lambda[etch_f77_rt::f_idx(mn1)] = a[etch_f77_rt::f_idx2(n, n, m)] + shift[etch_f77_rt::f_idx(1)];
                icount = 0;
                n = n - 1;
                __label = 21;
                continue 'dispatch;
            }
            25 => {
                // DETERMINE SHIFT
                shift[etch_f77_rt::f_idx(2)] = (a[etch_f77_rt::f_idx2(n-1, n-1, m)]+a[etch_f77_rt::f_idx2(n, n, m)] + etch_f77_rt::f_csqrt((a[etch_f77_rt::f_idx2(n-1, n-1, m)]+a[etch_f77_rt::f_idx2(n, n, m)])* (a[etch_f77_rt::f_idx2(n-1, n-1, m)]+a[etch_f77_rt::f_idx2(n, n, m)]) - 4.0*(a[etch_f77_rt::f_idx2(n, n, m)]*a[etch_f77_rt::f_idx2(n-1, n-1, m)]-a[etch_f77_rt::f_idx2(n, n-1, m)]* a[etch_f77_rt::f_idx2(n-1, n, m)])))/2.0;
                if ((shift[etch_f77_rt::f_idx(2)]).re as f32) != 0.0 || etch_f77_rt::f_aimag(shift[etch_f77_rt::f_idx(2)]) != 0.0 {
                    __label = 26;
                    continue 'dispatch;
                }
                shift[etch_f77_rt::f_idx(3)] = a[etch_f77_rt::f_idx2(n-1, n-1, m)] + a[etch_f77_rt::f_idx2(n, n, m)];
                __label = 27;
                continue 'dispatch;
            }
            26 => {
                shift[etch_f77_rt::f_idx(3)] = (a[etch_f77_rt::f_idx2(n, n, m)]*a[etch_f77_rt::f_idx2(n-1, n-1, m)] - a[etch_f77_rt::f_idx2(n, n-1, m)]*a[etch_f77_rt::f_idx2(n-1, n, m)])/shift[etch_f77_rt::f_idx(2)];
                __label = 27;
            }
            27 => {
                if etch_f77_rt::f_cabs(shift[etch_f77_rt::f_idx(2)]-a[etch_f77_rt::f_idx2(n, n, m)]) < etch_f77_rt::f_cabs(shift[etch_f77_rt::f_idx(3)]-a[etch_f77_rt::f_idx2(n, n, m)]) {
                    __label = 28;
                    continue 'dispatch;
                }
                index = 3;
                __label = 29;
                continue 'dispatch;
            }
            28 => {
                index = 2;
                __label = 29;
            }
            29 => {
                if etch_f77_rt::f_cabs(a[etch_f77_rt::f_idx2(n-1, n-2, m)]) >= eps {
                    __label = 30;
                    continue 'dispatch;
                }
                lambda[etch_f77_rt::f_idx(mn1)] = shift[etch_f77_rt::f_idx(2)] + shift[etch_f77_rt::f_idx(1)];
                lambda[etch_f77_rt::f_idx(mn1+1)] = shift[etch_f77_rt::f_idx(3)] + shift[etch_f77_rt::f_idx(1)];
                icount = 0;
                n = n - 2;
                __label = 20;
                continue 'dispatch;
            }
            30 => {
                shift[etch_f77_rt::f_idx(1)] = shift[etch_f77_rt::f_idx(1)] + shift[etch_f77_rt::f_idx(index)];
                i = 1;
                let __do_end_143 = n;
                let __do_step_143 = 1;
                while (__do_step_143 > 0 && i <= __do_end_143) || (__do_step_143 < 0 && i >= __do_end_143) {
                    a[etch_f77_rt::f_idx2(i, i, m)] = a[etch_f77_rt::f_idx2(i, i, m)] - shift[etch_f77_rt::f_idx(index)];
                    i = i + __do_step_143;
                }
                // PERFORM GIVENS ROTATIONS, QR ITERATES
                if icount <= 20 {
                    __label = 32;
                    continue 'dispatch;
                }
                (*ncal) = m - n;
                __label = 37;
                continue 'dispatch;
            }
            32 => {
                nm1 = n - 1;
                temp1 = a[etch_f77_rt::f_idx2(1, 1, m)];
                temp2 = a[etch_f77_rt::f_idx2(2, 1, m)];
                r = 1;
                __do_end_115 = nm1;
                __do_step_115 = 1;
                if (__do_step_115 > 0 && r <= __do_end_115) || (__do_step_115 < 0 && r >= __do_end_115) {
                    __label = 1000115;
                } else {
                    __label = 2000115;
                }
            }
            1000115 => {
                rp1 = r + 1;
                rho = f32::sqrt((((temp1).re as f32)).powi(2) + (etch_f77_rt::f_aimag(temp1)).powi(2) + (((temp2).re as f32)).powi(2) + (etch_f77_rt::f_aimag(temp2)).powi(2));
                if rho == 0.0 {
                    __label = 36;
                    continue 'dispatch;
                }
                cos = temp1/rho;
                sin = temp2/rho;
                index = i32::max(r-1, 1);
                i = index;
                let __do_end_162 = n;
                let __do_step_162 = 1;
                while (__do_step_162 > 0 && i <= __do_end_162) || (__do_step_162 < 0 && i >= __do_end_162) {
                    temp = etch_f77_rt::f_conjg(cos)*a[etch_f77_rt::f_idx2(r, i, m)] + etch_f77_rt::f_conjg(sin)*a[etch_f77_rt::f_idx2(rp1, i, m)];
                    a[etch_f77_rt::f_idx2(rp1, i, m)] = -sin*a[etch_f77_rt::f_idx2(r, i, m)] + cos*a[etch_f77_rt::f_idx2(rp1, i, m)];
                    a[etch_f77_rt::f_idx2(r, i, m)] = temp;
                    i = i + __do_step_162;
                }
                temp1 = a[etch_f77_rt::f_idx2(rp1, rp1, m)];
                temp2 = a[etch_f77_rt::f_idx2(r+2, r+1, m)];
                i = 1;
                let __do_end_168 = r;
                let __do_step_168 = 1;
                while (__do_step_168 > 0 && i <= __do_end_168) || (__do_step_168 < 0 && i >= __do_end_168) {
                    temp = cos*a[etch_f77_rt::f_idx2(i, r, m)] + sin*a[etch_f77_rt::f_idx2(i, rp1, m)];
                    a[etch_f77_rt::f_idx2(i, rp1, m)] = -etch_f77_rt::f_conjg(sin)*a[etch_f77_rt::f_idx2(i, r, m)] + etch_f77_rt::f_conjg(cos)*a[etch_f77_rt::f_idx2(i, rp1, m)];
                    a[etch_f77_rt::f_idx2(i, r, m)] = temp;
                    i = i + __do_step_168;
                }
                index = i32::min(r+2, n);
                i = rp1;
                let __do_end_173 = index;
                let __do_step_173 = 1;
                while (__do_step_173 > 0 && i <= __do_end_173) || (__do_step_173 < 0 && i >= __do_end_173) {
                    a[etch_f77_rt::f_idx2(i, r, m)] = sin*a[etch_f77_rt::f_idx2(i, rp1, m)];
                    a[etch_f77_rt::f_idx2(i, rp1, m)] = etch_f77_rt::f_conjg(cos)*a[etch_f77_rt::f_idx2(i, rp1, m)];
                    i = i + __do_step_173;
                }
                __label = 36;
            }
            36 => {
                r = r + __do_step_115;
                if (__do_step_115 > 0 && r <= __do_end_115) || (__do_step_115 < 0 && r >= __do_end_115) {
                    __label = 1000115;
                    continue 'dispatch;
                }
                __label = 2000115;
            }
            2000115 => {
                icount = icount + 1;
                __label = 22;
                continue 'dispatch;
            }
            37 => {
                // CALCULATE VECTORS
                if (*ncal) == 0 || nvec == 0 {
                    __label = 62;
                    continue 'dispatch;
                }
                n = m;
                nm1 = n - 1;
                if n != 2 {
                    __label = 38;
                    continue 'dispatch;
                }
                eps = f32::max(etch_f77_rt::f_cabs(lambda[etch_f77_rt::f_idx(1)]), etch_f77_rt::f_cabs(lambda[etch_f77_rt::f_idx(2)]))*1.0e-8_f32;
                if eps == 0.0 {
                    eps = 1.0e-12_f32;
                }
                h[etch_f77_rt::f_idx2(1, 1, m)] = a[etch_f77_rt::f_idx2(1, 1, m)];
                h[etch_f77_rt::f_idx2(1, 2, m)] = a[etch_f77_rt::f_idx2(1, 2, m)];
                h[etch_f77_rt::f_idx2(2, 1, m)] = a[etch_f77_rt::f_idx2(2, 1, m)];
                h[etch_f77_rt::f_idx2(2, 2, m)] = a[etch_f77_rt::f_idx2(2, 2, m)];
                __label = 38;
            }
            38 => {
                l = 1;
                __do_end_149 = (*ncal);
                __do_step_149 = 1;
                if (__do_step_149 > 0 && l <= __do_end_149) || (__do_step_149 < 0 && l >= __do_end_149) {
                    __label = 1000149;
                } else {
                    __label = 2000149;
                }
            }
            1000149 => {
                i = 1;
                let __do_end_193 = n;
                let __do_step_193 = 1;
                while (__do_step_193 > 0 && i <= __do_end_193) || (__do_step_193 < 0 && i >= __do_end_193) {
                    j = 1;
                    let __do_end_194 = n;
                    let __do_step_194 = 1;
                    while (__do_step_194 > 0 && j <= __do_end_194) || (__do_step_194 < 0 && j >= __do_end_194) {
                        hl[etch_f77_rt::f_idx2(i, j, m)] = h[etch_f77_rt::f_idx2(i, j, m)];
                        j = j + __do_step_194;
                    }
                    hl[etch_f77_rt::f_idx2(i, i, m)] = hl[etch_f77_rt::f_idx2(i, i, m)] - lambda[etch_f77_rt::f_idx(l)];
                    i = i + __do_step_193;
                }
                i = 1;
                __do_end_154 = nm1;
                __do_step_154 = 1;
                if (__do_step_154 > 0 && i <= __do_end_154) || (__do_step_154 < 0 && i >= __do_end_154) {
                    __label = 1000154;
                } else {
                    __label = 2000154;
                }
            }
            1000154 => {
                mult[etch_f77_rt::f_idx(i)] = etch_f77_rt::Complex32::from_f32((0.0) as f32);
                inth[etch_f77_rt::f_idx(i)] = false;
                ip1 = i + 1;
                if etch_f77_rt::f_cabs(hl[etch_f77_rt::f_idx2(i+1, i, m)]) <= etch_f77_rt::f_cabs(hl[etch_f77_rt::f_idx2(i, i, m)]) {
                    __label = 42;
                    continue 'dispatch;
                }
                inth[etch_f77_rt::f_idx(i)] = true;
                j = i;
                let __do_end_203 = n;
                let __do_step_203 = 1;
                while (__do_step_203 > 0 && j <= __do_end_203) || (__do_step_203 < 0 && j >= __do_end_203) {
                    temp = hl[etch_f77_rt::f_idx2(i+1, j, m)];
                    hl[etch_f77_rt::f_idx2(i+1, j, m)] = hl[etch_f77_rt::f_idx2(i, j, m)];
                    hl[etch_f77_rt::f_idx2(i, j, m)] = temp;
                    j = j + __do_step_203;
                }
                __label = 42;
            }
            42 => {
                if ((hl[etch_f77_rt::f_idx2(i, i, m)]).re as f32) == 0.0 && etch_f77_rt::f_aimag(hl[etch_f77_rt::f_idx2(i, i, m)]) == 0.0 {
                    __label = 44;
                    continue 'dispatch;
                }
                mult[etch_f77_rt::f_idx(i)] = -hl[etch_f77_rt::f_idx2(i+1, i, m)]/hl[etch_f77_rt::f_idx2(i, i, m)];
                j = ip1;
                let __do_end_209 = n;
                let __do_step_209 = 1;
                while (__do_step_209 > 0 && j <= __do_end_209) || (__do_step_209 < 0 && j >= __do_end_209) {
                    hl[etch_f77_rt::f_idx2(i+1, j, m)] = hl[etch_f77_rt::f_idx2(i+1, j, m)] + mult[etch_f77_rt::f_idx(i)]*hl[etch_f77_rt::f_idx2(i, j, m)];
                    j = j + __do_step_209;
                }
                __label = 44;
            }
            44 => {
                i = i + __do_step_154;
                if (__do_step_154 > 0 && i <= __do_end_154) || (__do_step_154 < 0 && i >= __do_end_154) {
                    __label = 1000154;
                    continue 'dispatch;
                }
                __label = 2000154;
            }
            2000154 => {
                i = 1;
                let __do_end_212 = n;
                let __do_step_212 = 1;
                while (__do_step_212 > 0 && i <= __do_end_212) || (__do_step_212 < 0 && i >= __do_end_212) {
                    vect[etch_f77_rt::f_idx(i)] = etch_f77_rt::Complex32::from_f32((1.0) as f32);
                    i = i + __do_step_212;
                }
                twice = false;
                __label = 46;
            }
            46 => {
                if ((hl[etch_f77_rt::f_idx2(n, n, m)]).re as f32) == 0.0 && etch_f77_rt::f_aimag(hl[etch_f77_rt::f_idx2(n, n, m)]) == 0.0 {
                    hl[etch_f77_rt::f_idx2(n, n, m)] = etch_f77_rt::Complex32::from_f32((eps) as f32);
                }
                vect[etch_f77_rt::f_idx(n)] = vect[etch_f77_rt::f_idx(n)]/hl[etch_f77_rt::f_idx2(n, n, m)];
                i = 1;
                let __do_end_217 = nm1;
                let __do_step_217 = 1;
                while (__do_step_217 > 0 && i <= __do_end_217) || (__do_step_217 < 0 && i >= __do_end_217) {
                    k = n - i;
                    j = k;
                    let __do_end_219 = nm1;
                    let __do_step_219 = 1;
                    while (__do_step_219 > 0 && j <= __do_end_219) || (__do_step_219 < 0 && j >= __do_end_219) {
                        vect[etch_f77_rt::f_idx(k)] = vect[etch_f77_rt::f_idx(k)] - hl[etch_f77_rt::f_idx2(k, j+1, m)]*vect[etch_f77_rt::f_idx(j+1)];
                        j = j + __do_step_219;
                    }
                    if ((hl[etch_f77_rt::f_idx2(k, k, m)]).re as f32) == 0.0 && etch_f77_rt::f_aimag(hl[etch_f77_rt::f_idx2(k, k, m)]) == 0.0 {
                        hl[etch_f77_rt::f_idx2(k, k, m)] = etch_f77_rt::Complex32::from_f32((eps) as f32);
                    }
                    vect[etch_f77_rt::f_idx(k)] = vect[etch_f77_rt::f_idx(k)]/hl[etch_f77_rt::f_idx2(k, k, m)];
                    i = i + __do_step_217;
                }
                big = 0.0_f32;
                i = 1;
                let __do_end_224 = n;
                let __do_step_224 = 1;
                while (__do_step_224 > 0 && i <= __do_end_224) || (__do_step_224 < 0 && i >= __do_end_224) {
                    sum = f32::abs(((vect[etch_f77_rt::f_idx(i)]).re as f32)) + f32::abs(etch_f77_rt::f_aimag(vect[etch_f77_rt::f_idx(i)]));
                    if sum > big {
                        big = sum;
                    }
                    i = i + __do_step_224;
                }
                i = 1;
                let __do_end_227 = n;
                let __do_step_227 = 1;
                while (__do_step_227 > 0 && i <= __do_end_227) || (__do_step_227 < 0 && i >= __do_end_227) {
                    vect[etch_f77_rt::f_idx(i)] = vect[etch_f77_rt::f_idx(i)]/big;
                    i = i + __do_step_227;
                }
                if twice {
                    __label = 52;
                    continue 'dispatch;
                }
                i = 1;
                __do_end_187 = nm1;
                __do_step_187 = 1;
                if (__do_step_187 > 0 && i <= __do_end_187) || (__do_step_187 < 0 && i >= __do_end_187) {
                    __label = 1000187;
                } else {
                    __label = 2000187;
                }
            }
            1000187 => {
                if ! inth[etch_f77_rt::f_idx(i)] {
                    __label = 51;
                    continue 'dispatch;
                }
                temp = vect[etch_f77_rt::f_idx(i)];
                vect[etch_f77_rt::f_idx(i)] = vect[etch_f77_rt::f_idx(i+1)];
                vect[etch_f77_rt::f_idx(i+1)] = temp;
                __label = 51;
            }
            51 => {
                vect[etch_f77_rt::f_idx(i+1)] = vect[etch_f77_rt::f_idx(i+1)] + mult[etch_f77_rt::f_idx(i)]*vect[etch_f77_rt::f_idx(i)];
                i = i + __do_step_187;
                if (__do_step_187 > 0 && i <= __do_end_187) || (__do_step_187 < 0 && i >= __do_end_187) {
                    __label = 1000187;
                    continue 'dispatch;
                }
                __label = 2000187;
            }
            2000187 => {
                twice = true;
                __label = 46;
                continue 'dispatch;
            }
            52 => {
                if n == 2 {
                    __label = 55;
                    continue 'dispatch;
                }
                nm2 = n - 2;
                i = 1;
                let __do_end_240 = nm2;
                let __do_step_240 = 1;
                while (__do_step_240 > 0 && i <= __do_end_240) || (__do_step_240 < 0 && i >= __do_end_240) {
                    n1i = n - 1 - i;
                    ni1 = n - i + 1;
                    j = ni1;
                    let __do_end_243 = n;
                    let __do_step_243 = 1;
                    while (__do_step_243 > 0 && j <= __do_end_243) || (__do_step_243 < 0 && j >= __do_end_243) {
                        vect[etch_f77_rt::f_idx(j)] = h[etch_f77_rt::f_idx2(j, n1i, m)]*vect[etch_f77_rt::f_idx(n1i+1)] + vect[etch_f77_rt::f_idx(j)];
                        j = j + __do_step_243;
                    }
                    index = int[etch_f77_rt::f_idx(n1i)];
                    temp = vect[etch_f77_rt::f_idx(n1i+1)];
                    vect[etch_f77_rt::f_idx(n1i+1)] = vect[etch_f77_rt::f_idx(index)];
                    vect[etch_f77_rt::f_idx(index)] = temp;
                    i = i + __do_step_240;
                }
                __label = 55;
            }
            55 => {
                i = 1;
                let __do_end_249 = n;
                let __do_step_249 = 1;
                while (__do_step_249 > 0 && i <= __do_end_249) || (__do_step_249 < 0 && i >= __do_end_249) {
                    a[etch_f77_rt::f_idx2(i, l, m)] = vect[etch_f77_rt::f_idx(i)];
                    i = i + __do_step_249;
                }
                l = l + __do_step_149;
                if (__do_step_149 > 0 && l <= __do_end_149) || (__do_step_149 < 0 && l >= __do_end_149) {
                    __label = 1000149;
                    continue 'dispatch;
                }
                __label = 2000149;
            }
            2000149 => {
                j = 1;
                __do_end_208 = (*ncal);
                __do_step_208 = 1;
                if (__do_step_208 > 0 && j <= __do_end_208) || (__do_step_208 < 0 && j >= __do_end_208) {
                    __label = 1000208;
                } else {
                    __label = 2000208;
                }
            }
            1000208 => {
                te = 0.0_f32;
                i = 1;
                __do_end_210 = n;
                __do_step_210 = 1;
                if (__do_step_210 > 0 && i <= __do_end_210) || (__do_step_210 < 0 && i >= __do_end_210) {
                    __label = 1000210;
                } else {
                    __label = 2000210;
                }
            }
            1000210 => {
                tem = etch_f77_rt::f_cabs(a[etch_f77_rt::f_idx2(i, j, m)]);
                if te > tem {
                    __label = 58;
                    continue 'dispatch;
                }
                l = i;
                te = tem;
                __label = 58;
            }
            58 => {
                i = i + __do_step_210;
                if (__do_step_210 > 0 && i <= __do_end_210) || (__do_step_210 < 0 && i >= __do_end_210) {
                    __label = 1000210;
                    continue 'dispatch;
                }
                __label = 2000210;
            }
            2000210 => {
                temp1 = a[etch_f77_rt::f_idx2(l, j, m)];
                i = 1;
                let __do_end_260 = n;
                let __do_step_260 = 1;
                while (__do_step_260 > 0 && i <= __do_end_260) || (__do_step_260 < 0 && i >= __do_end_260) {
                    a[etch_f77_rt::f_idx2(i, j, m)] = a[etch_f77_rt::f_idx2(i, j, m)]/temp1;
                    i = i + __do_step_260;
                }
                j = j + __do_step_208;
                if (__do_step_208 > 0 && j <= __do_end_208) || (__do_step_208 < 0 && j >= __do_end_208) {
                    __label = 1000208;
                    continue 'dispatch;
                }
                __label = 2000208;
            }
            2000208 => {
                __label = 62;
            }
            62 => {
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
    fn allmat_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_a[0] = etch_f77_rt::Complex32::new(-1.250000_f32, -0.250000_f32);
            a_a[1] = etch_f77_rt::Complex32::new(-1.750000_f32, 3.750000_f32);
            a_a[2] = etch_f77_rt::Complex32::new(-1.000000_f32, -1.500000_f32);
            a_a[3] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.000000_f32);
            a_a[4] = etch_f77_rt::Complex32::new(3.000000_f32, -1.500000_f32);
            a_a[5] = etch_f77_rt::Complex32::new(2.000000_f32, -1.250000_f32);
            a_a[6] = etch_f77_rt::Complex32::new(-2.500000_f32, -0.250000_f32);
            a_a[7] = etch_f77_rt::Complex32::new(0.250000_f32, 0.750000_f32);
            a_a[8] = etch_f77_rt::Complex32::new(-3.750000_f32, -3.250000_f32);
            a_a[9] = etch_f77_rt::Complex32::new(-1.000000_f32, -3.750000_f32);
            a_a[10] = etch_f77_rt::Complex32::new(-3.000000_f32, -3.000000_f32);
            a_a[11] = etch_f77_rt::Complex32::new(-0.750000_f32, 3.250000_f32);
            a_a[12] = etch_f77_rt::Complex32::new(1.000000_f32, -0.750000_f32);
            a_a[13] = etch_f77_rt::Complex32::new(2.000000_f32, 0.750000_f32);
            a_a[14] = etch_f77_rt::Complex32::new(2.000000_f32, -0.500000_f32);
            a_a[15] = etch_f77_rt::Complex32::new(-3.250000_f32, 1.250000_f32);
            a_a[16] = etch_f77_rt::Complex32::new(-1.750000_f32, -0.500000_f32);
            a_a[17] = etch_f77_rt::Complex32::new(3.000000_f32, -1.500000_f32);
            a_a[18] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_a[19] = etch_f77_rt::Complex32::new(-3.500000_f32, -1.250000_f32);
            a_a[20] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.500000_f32);
            a_a[21] = etch_f77_rt::Complex32::new(-1.500000_f32, 2.000000_f32);
            a_a[22] = etch_f77_rt::Complex32::new(-3.750000_f32, -1.750000_f32);
            a_a[23] = etch_f77_rt::Complex32::new(-1.250000_f32, -0.750000_f32);
            a_a[24] = etch_f77_rt::Complex32::new(0.250000_f32, 0.750000_f32);
            a_a[25] = etch_f77_rt::Complex32::new(-0.500000_f32, 1.500000_f32);
            a_a[26] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.250000_f32);
            a_a[27] = etch_f77_rt::Complex32::new(-2.500000_f32, 3.250000_f32);
            a_a[28] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.500000_f32);
            a_a[29] = etch_f77_rt::Complex32::new(-3.500000_f32, -1.250000_f32);
            a_a[30] = etch_f77_rt::Complex32::new(-1.750000_f32, 2.500000_f32);
            a_a[31] = etch_f77_rt::Complex32::new(2.000000_f32, 1.500000_f32);
            let mut a_lambda: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_lambda[0] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.250000_f32);
            a_lambda[1] = etch_f77_rt::Complex32::new(3.250000_f32, -2.750000_f32);
            a_lambda[2] = etch_f77_rt::Complex32::new(-0.750000_f32, -3.250000_f32);
            a_lambda[3] = etch_f77_rt::Complex32::new(1.250000_f32, 0.250000_f32);
            a_lambda[4] = etch_f77_rt::Complex32::new(3.000000_f32, 3.250000_f32);
            a_lambda[5] = etch_f77_rt::Complex32::new(-2.000000_f32, 1.750000_f32);
            a_lambda[6] = etch_f77_rt::Complex32::new(-1.500000_f32, -2.500000_f32);
            a_lambda[7] = etch_f77_rt::Complex32::new(-2.750000_f32, 0.750000_f32);
            a_lambda[8] = etch_f77_rt::Complex32::new(-2.750000_f32, -3.500000_f32);
            a_lambda[9] = etch_f77_rt::Complex32::new(3.750000_f32, 1.750000_f32);
            a_lambda[10] = etch_f77_rt::Complex32::new(-0.750000_f32, -3.500000_f32);
            a_lambda[11] = etch_f77_rt::Complex32::new(2.000000_f32, 3.250000_f32);
            a_lambda[12] = etch_f77_rt::Complex32::new(3.500000_f32, 3.500000_f32);
            a_lambda[13] = etch_f77_rt::Complex32::new(-2.000000_f32, -1.500000_f32);
            a_lambda[14] = etch_f77_rt::Complex32::new(-3.000000_f32, 2.750000_f32);
            a_lambda[15] = etch_f77_rt::Complex32::new(-3.250000_f32, -2.000000_f32);
            a_lambda[16] = etch_f77_rt::Complex32::new(-3.250000_f32, 3.250000_f32);
            a_lambda[17] = etch_f77_rt::Complex32::new(1.500000_f32, 2.500000_f32);
            a_lambda[18] = etch_f77_rt::Complex32::new(-2.750000_f32, -1.750000_f32);
            a_lambda[19] = etch_f77_rt::Complex32::new(-2.000000_f32, 0.750000_f32);
            a_lambda[20] = etch_f77_rt::Complex32::new(-3.250000_f32, 3.500000_f32);
            a_lambda[21] = etch_f77_rt::Complex32::new(-2.000000_f32, 0.500000_f32);
            a_lambda[22] = etch_f77_rt::Complex32::new(-2.750000_f32, -2.000000_f32);
            a_lambda[23] = etch_f77_rt::Complex32::new(2.750000_f32, -2.000000_f32);
            a_lambda[24] = etch_f77_rt::Complex32::new(2.250000_f32, 3.750000_f32);
            a_lambda[25] = etch_f77_rt::Complex32::new(1.500000_f32, -0.250000_f32);
            a_lambda[26] = etch_f77_rt::Complex32::new(0.500000_f32, 1.500000_f32);
            a_lambda[27] = etch_f77_rt::Complex32::new(-0.250000_f32, -2.000000_f32);
            a_lambda[28] = etch_f77_rt::Complex32::new(-1.000000_f32, 0.750000_f32);
            a_lambda[29] = etch_f77_rt::Complex32::new(2.250000_f32, 0.750000_f32);
            a_lambda[30] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.500000_f32);
            a_lambda[31] = etch_f77_rt::Complex32::new(1.750000_f32, -0.250000_f32);
            let mut a_h: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_h[0] = etch_f77_rt::Complex32::new(1.500000_f32, 3.000000_f32);
            a_h[1] = etch_f77_rt::Complex32::new(-3.250000_f32, 1.750000_f32);
            a_h[2] = etch_f77_rt::Complex32::new(3.250000_f32, 0.750000_f32);
            a_h[3] = etch_f77_rt::Complex32::new(-0.500000_f32, 2.000000_f32);
            a_h[4] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.000000_f32);
            a_h[5] = etch_f77_rt::Complex32::new(0.500000_f32, -0.750000_f32);
            a_h[6] = etch_f77_rt::Complex32::new(-3.000000_f32, 2.250000_f32);
            a_h[7] = etch_f77_rt::Complex32::new(0.500000_f32, -3.750000_f32);
            a_h[8] = etch_f77_rt::Complex32::new(1.250000_f32, -0.750000_f32);
            a_h[9] = etch_f77_rt::Complex32::new(1.000000_f32, 0.750000_f32);
            a_h[10] = etch_f77_rt::Complex32::new(1.500000_f32, 2.000000_f32);
            a_h[11] = etch_f77_rt::Complex32::new(3.750000_f32, -0.500000_f32);
            a_h[12] = etch_f77_rt::Complex32::new(3.500000_f32, 1.750000_f32);
            a_h[13] = etch_f77_rt::Complex32::new(1.750000_f32, 0.750000_f32);
            a_h[14] = etch_f77_rt::Complex32::new(1.000000_f32, -2.500000_f32);
            a_h[15] = etch_f77_rt::Complex32::new(-3.000000_f32, 0.750000_f32);
            a_h[16] = etch_f77_rt::Complex32::new(1.250000_f32, -3.000000_f32);
            a_h[17] = etch_f77_rt::Complex32::new(-1.250000_f32, 0.750000_f32);
            a_h[18] = etch_f77_rt::Complex32::new(0.750000_f32, -3.500000_f32);
            a_h[19] = etch_f77_rt::Complex32::new(1.750000_f32, -2.500000_f32);
            a_h[20] = etch_f77_rt::Complex32::new(1.500000_f32, -3.250000_f32);
            a_h[21] = etch_f77_rt::Complex32::new(-2.750000_f32, 3.750000_f32);
            a_h[22] = etch_f77_rt::Complex32::new(-3.000000_f32, 2.250000_f32);
            a_h[23] = etch_f77_rt::Complex32::new(2.250000_f32, -2.500000_f32);
            a_h[24] = etch_f77_rt::Complex32::new(-2.500000_f32, 1.750000_f32);
            a_h[25] = etch_f77_rt::Complex32::new(-1.500000_f32, -2.500000_f32);
            a_h[26] = etch_f77_rt::Complex32::new(0.750000_f32, -3.750000_f32);
            a_h[27] = etch_f77_rt::Complex32::new(2.000000_f32, 0.750000_f32);
            a_h[28] = etch_f77_rt::Complex32::new(2.500000_f32, 2.750000_f32);
            a_h[29] = etch_f77_rt::Complex32::new(2.750000_f32, 1.500000_f32);
            a_h[30] = etch_f77_rt::Complex32::new(-3.750000_f32, -2.250000_f32);
            a_h[31] = etch_f77_rt::Complex32::new(-2.000000_f32, 0.750000_f32);
            let mut a_hl: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_hl[0] = etch_f77_rt::Complex32::new(2.250000_f32, -3.000000_f32);
            a_hl[1] = etch_f77_rt::Complex32::new(-1.750000_f32, -0.500000_f32);
            a_hl[2] = etch_f77_rt::Complex32::new(0.750000_f32, -3.250000_f32);
            a_hl[3] = etch_f77_rt::Complex32::new(2.000000_f32, -2.500000_f32);
            a_hl[4] = etch_f77_rt::Complex32::new(0.750000_f32, -2.750000_f32);
            a_hl[5] = etch_f77_rt::Complex32::new(1.000000_f32, -2.500000_f32);
            a_hl[6] = etch_f77_rt::Complex32::new(-1.000000_f32, 0.750000_f32);
            a_hl[7] = etch_f77_rt::Complex32::new(1.500000_f32, 3.750000_f32);
            a_hl[8] = etch_f77_rt::Complex32::new(1.250000_f32, 2.500000_f32);
            a_hl[9] = etch_f77_rt::Complex32::new(1.750000_f32, 1.250000_f32);
            a_hl[10] = etch_f77_rt::Complex32::new(0.500000_f32, 0.500000_f32);
            a_hl[11] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.750000_f32);
            a_hl[12] = etch_f77_rt::Complex32::new(3.000000_f32, -2.500000_f32);
            a_hl[13] = etch_f77_rt::Complex32::new(-2.000000_f32, 3.000000_f32);
            a_hl[14] = etch_f77_rt::Complex32::new(-1.000000_f32, -3.500000_f32);
            a_hl[15] = etch_f77_rt::Complex32::new(1.000000_f32, 0.750000_f32);
            a_hl[16] = etch_f77_rt::Complex32::new(-0.250000_f32, -0.500000_f32);
            a_hl[17] = etch_f77_rt::Complex32::new(-1.500000_f32, -0.750000_f32);
            a_hl[18] = etch_f77_rt::Complex32::new(2.250000_f32, 2.000000_f32);
            a_hl[19] = etch_f77_rt::Complex32::new(-3.000000_f32, -2.750000_f32);
            a_hl[20] = etch_f77_rt::Complex32::new(-1.750000_f32, 3.500000_f32);
            a_hl[21] = etch_f77_rt::Complex32::new(2.250000_f32, -3.750000_f32);
            a_hl[22] = etch_f77_rt::Complex32::new(-0.750000_f32, -0.500000_f32);
            a_hl[23] = etch_f77_rt::Complex32::new(-0.500000_f32, -3.500000_f32);
            a_hl[24] = etch_f77_rt::Complex32::new(-1.750000_f32, -3.000000_f32);
            a_hl[25] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.250000_f32);
            a_hl[26] = etch_f77_rt::Complex32::new(3.250000_f32, -1.500000_f32);
            a_hl[27] = etch_f77_rt::Complex32::new(1.500000_f32, 2.250000_f32);
            a_hl[28] = etch_f77_rt::Complex32::new(-3.750000_f32, -3.000000_f32);
            a_hl[29] = etch_f77_rt::Complex32::new(-1.250000_f32, 0.500000_f32);
            a_hl[30] = etch_f77_rt::Complex32::new(3.750000_f32, -2.250000_f32);
            a_hl[31] = etch_f77_rt::Complex32::new(-0.500000_f32, 2.750000_f32);
            let mut a_vect: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_vect[0] = etch_f77_rt::Complex32::new(-2.250000_f32, -0.500000_f32);
            a_vect[1] = etch_f77_rt::Complex32::new(-2.500000_f32, -0.750000_f32);
            a_vect[2] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.000000_f32);
            a_vect[3] = etch_f77_rt::Complex32::new(2.250000_f32, -2.750000_f32);
            a_vect[4] = etch_f77_rt::Complex32::new(-2.750000_f32, -1.250000_f32);
            a_vect[5] = etch_f77_rt::Complex32::new(-3.500000_f32, -3.250000_f32);
            a_vect[6] = etch_f77_rt::Complex32::new(2.000000_f32, -2.000000_f32);
            a_vect[7] = etch_f77_rt::Complex32::new(-0.500000_f32, -0.500000_f32);
            a_vect[8] = etch_f77_rt::Complex32::new(2.250000_f32, 2.250000_f32);
            a_vect[9] = etch_f77_rt::Complex32::new(-3.750000_f32, 0.500000_f32);
            a_vect[10] = etch_f77_rt::Complex32::new(1.500000_f32, 0.500000_f32);
            a_vect[11] = etch_f77_rt::Complex32::new(-1.500000_f32, 2.250000_f32);
            a_vect[12] = etch_f77_rt::Complex32::new(-1.250000_f32, -2.750000_f32);
            a_vect[13] = etch_f77_rt::Complex32::new(-0.250000_f32, -2.500000_f32);
            a_vect[14] = etch_f77_rt::Complex32::new(2.250000_f32, 3.750000_f32);
            a_vect[15] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.250000_f32);
            a_vect[16] = etch_f77_rt::Complex32::new(-2.500000_f32, -1.250000_f32);
            a_vect[17] = etch_f77_rt::Complex32::new(-1.500000_f32, -0.250000_f32);
            a_vect[18] = etch_f77_rt::Complex32::new(0.750000_f32, -0.250000_f32);
            a_vect[19] = etch_f77_rt::Complex32::new(-3.000000_f32, -0.250000_f32);
            a_vect[20] = etch_f77_rt::Complex32::new(-2.500000_f32, 0.750000_f32);
            a_vect[21] = etch_f77_rt::Complex32::new(3.500000_f32, -1.750000_f32);
            a_vect[22] = etch_f77_rt::Complex32::new(1.750000_f32, 2.500000_f32);
            a_vect[23] = etch_f77_rt::Complex32::new(3.500000_f32, 2.000000_f32);
            a_vect[24] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.250000_f32);
            a_vect[25] = etch_f77_rt::Complex32::new(1.750000_f32, 0.500000_f32);
            a_vect[26] = etch_f77_rt::Complex32::new(3.000000_f32, 3.750000_f32);
            a_vect[27] = etch_f77_rt::Complex32::new(-2.500000_f32, 1.000000_f32);
            a_vect[28] = etch_f77_rt::Complex32::new(3.500000_f32, -0.500000_f32);
            a_vect[29] = etch_f77_rt::Complex32::new(1.250000_f32, 2.000000_f32);
            a_vect[30] = etch_f77_rt::Complex32::new(1.750000_f32, -1.000000_f32);
            a_vect[31] = etch_f77_rt::Complex32::new(-3.000000_f32, -2.500000_f32);
            let mut a_mult: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_mult[0] = etch_f77_rt::Complex32::new(-0.250000_f32, -3.750000_f32);
            a_mult[1] = etch_f77_rt::Complex32::new(-0.750000_f32, -1.500000_f32);
            a_mult[2] = etch_f77_rt::Complex32::new(-2.500000_f32, 3.000000_f32);
            a_mult[3] = etch_f77_rt::Complex32::new(-1.500000_f32, 1.500000_f32);
            a_mult[4] = etch_f77_rt::Complex32::new(3.500000_f32, 2.750000_f32);
            a_mult[5] = etch_f77_rt::Complex32::new(-0.250000_f32, 3.500000_f32);
            a_mult[6] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.750000_f32);
            a_mult[7] = etch_f77_rt::Complex32::new(-0.500000_f32, 2.000000_f32);
            a_mult[8] = etch_f77_rt::Complex32::new(3.500000_f32, 0.500000_f32);
            a_mult[9] = etch_f77_rt::Complex32::new(-3.750000_f32, -1.500000_f32);
            a_mult[10] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.000000_f32);
            a_mult[11] = etch_f77_rt::Complex32::new(-1.000000_f32, -3.000000_f32);
            a_mult[12] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.000000_f32);
            a_mult[13] = etch_f77_rt::Complex32::new(-3.000000_f32, 1.000000_f32);
            a_mult[14] = etch_f77_rt::Complex32::new(3.750000_f32, 2.750000_f32);
            a_mult[15] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.000000_f32);
            a_mult[16] = etch_f77_rt::Complex32::new(2.250000_f32, 3.750000_f32);
            a_mult[17] = etch_f77_rt::Complex32::new(0.750000_f32, 0.500000_f32);
            a_mult[18] = etch_f77_rt::Complex32::new(2.250000_f32, -2.000000_f32);
            a_mult[19] = etch_f77_rt::Complex32::new(-1.000000_f32, -1.250000_f32);
            a_mult[20] = etch_f77_rt::Complex32::new(-0.500000_f32, -3.750000_f32);
            a_mult[21] = etch_f77_rt::Complex32::new(2.000000_f32, -3.250000_f32);
            a_mult[22] = etch_f77_rt::Complex32::new(-2.250000_f32, 1.000000_f32);
            a_mult[23] = etch_f77_rt::Complex32::new(2.750000_f32, -3.500000_f32);
            a_mult[24] = etch_f77_rt::Complex32::new(-1.250000_f32, 0.250000_f32);
            a_mult[25] = etch_f77_rt::Complex32::new(-2.000000_f32, -1.500000_f32);
            a_mult[26] = etch_f77_rt::Complex32::new(2.750000_f32, 2.500000_f32);
            a_mult[27] = etch_f77_rt::Complex32::new(-0.750000_f32, -1.000000_f32);
            a_mult[28] = etch_f77_rt::Complex32::new(-0.500000_f32, -3.000000_f32);
            a_mult[29] = etch_f77_rt::Complex32::new(1.750000_f32, -0.250000_f32);
            a_mult[30] = etch_f77_rt::Complex32::new(-0.750000_f32, 0.750000_f32);
            a_mult[31] = etch_f77_rt::Complex32::new(2.000000_f32, -0.250000_f32);
            let mut a_inth: Vec<bool> = vec![false; 2048];
            a_inth[0] = true;
            a_inth[1] = false;
            a_inth[2] = true;
            a_inth[3] = false;
            a_inth[4] = true;
            a_inth[5] = false;
            a_inth[6] = true;
            a_inth[7] = false;
            a_inth[8] = true;
            a_inth[9] = false;
            a_inth[10] = true;
            a_inth[11] = false;
            a_inth[12] = true;
            a_inth[13] = false;
            a_inth[14] = true;
            a_inth[15] = false;
            a_inth[16] = true;
            a_inth[17] = false;
            a_inth[18] = true;
            a_inth[19] = false;
            a_inth[20] = true;
            a_inth[21] = false;
            a_inth[22] = true;
            a_inth[23] = false;
            a_inth[24] = true;
            a_inth[25] = false;
            a_inth[26] = true;
            a_inth[27] = false;
            a_inth[28] = true;
            a_inth[29] = false;
            a_inth[30] = true;
            a_inth[31] = false;
            let mut a_int: Vec<i32> = vec![0i32; 2048];
            a_int[0] = 1i32;
            a_int[1] = 2i32;
            a_int[2] = 3i32;
            a_int[3] = 4i32;
            a_int[4] = 1i32;
            a_int[5] = 2i32;
            a_int[6] = 3i32;
            a_int[7] = 4i32;
            a_int[8] = 1i32;
            a_int[9] = 2i32;
            a_int[10] = 3i32;
            a_int[11] = 4i32;
            a_int[12] = 1i32;
            a_int[13] = 2i32;
            a_int[14] = 3i32;
            a_int[15] = 4i32;
            a_int[16] = 1i32;
            a_int[17] = 2i32;
            a_int[18] = 3i32;
            a_int[19] = 4i32;
            a_int[20] = 1i32;
            a_int[21] = 2i32;
            a_int[22] = 3i32;
            a_int[23] = 4i32;
            a_int[24] = 1i32;
            a_int[25] = 2i32;
            a_int[26] = 3i32;
            a_int[27] = 4i32;
            a_int[28] = 1i32;
            a_int[29] = 2i32;
            a_int[30] = 3i32;
            a_int[31] = 4i32;
            let mut a_m: i32 = 1i32;
            let mut a_ncal: i32 = 3i32;
            let mut a_iopt1: i32 = 1i32;
            allmat(&mut a_a, &mut a_lambda, &mut a_h, &mut a_hl, &mut a_vect, &mut a_mult, &mut a_inth, &mut a_int, a_m, &mut a_ncal, a_iopt1);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("       A({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_lambda.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("  LAMBDA({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_h.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("       H({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_hl.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("      HL({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_vect.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("    VECT({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_mult.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("    MULT({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_inth.iter().enumerate() {
                if val == false { continue; }
                out.push_str(&format!("    INTH({:4})={}\n", idx0 + 1, if val { "T" } else { "F" }));
            }
            for (idx0, &val) in a_int.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     INT({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    NCAL({:4})={:08X}\n", 1, a_ncal as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_a: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_a[0] = etch_f77_rt::Complex32::new(-0.500000_f32, -2.500000_f32);
            a_a[1] = etch_f77_rt::Complex32::new(-3.750000_f32, 1.250000_f32);
            a_a[2] = etch_f77_rt::Complex32::new(3.750000_f32, 2.750000_f32);
            a_a[3] = etch_f77_rt::Complex32::new(0.750000_f32, -0.250000_f32);
            a_a[4] = etch_f77_rt::Complex32::new(3.000000_f32, 2.750000_f32);
            a_a[5] = etch_f77_rt::Complex32::new(-2.250000_f32, -3.000000_f32);
            a_a[6] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.750000_f32);
            a_a[7] = etch_f77_rt::Complex32::new(2.500000_f32, -3.500000_f32);
            a_a[8] = etch_f77_rt::Complex32::new(1.500000_f32, -1.750000_f32);
            a_a[9] = etch_f77_rt::Complex32::new(3.750000_f32, -3.000000_f32);
            a_a[10] = etch_f77_rt::Complex32::new(2.500000_f32, -1.250000_f32);
            a_a[11] = etch_f77_rt::Complex32::new(-2.500000_f32, -2.500000_f32);
            a_a[12] = etch_f77_rt::Complex32::new(-1.500000_f32, -0.250000_f32);
            a_a[13] = etch_f77_rt::Complex32::new(2.500000_f32, 2.500000_f32);
            a_a[14] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.250000_f32);
            a_a[15] = etch_f77_rt::Complex32::new(3.500000_f32, 1.250000_f32);
            a_a[16] = etch_f77_rt::Complex32::new(0.250000_f32, 3.250000_f32);
            a_a[17] = etch_f77_rt::Complex32::new(-3.500000_f32, 1.250000_f32);
            a_a[18] = etch_f77_rt::Complex32::new(2.000000_f32, 0.250000_f32);
            a_a[19] = etch_f77_rt::Complex32::new(-3.500000_f32, 0.250000_f32);
            a_a[20] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_a[21] = etch_f77_rt::Complex32::new(-3.250000_f32, 1.750000_f32);
            a_a[22] = etch_f77_rt::Complex32::new(1.750000_f32, -2.500000_f32);
            a_a[23] = etch_f77_rt::Complex32::new(2.500000_f32, -2.000000_f32);
            a_a[24] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.750000_f32);
            a_a[25] = etch_f77_rt::Complex32::new(-2.500000_f32, -2.500000_f32);
            a_a[26] = etch_f77_rt::Complex32::new(1.250000_f32, 0.500000_f32);
            a_a[27] = etch_f77_rt::Complex32::new(-3.750000_f32, 2.500000_f32);
            a_a[28] = etch_f77_rt::Complex32::new(1.750000_f32, 3.500000_f32);
            a_a[29] = etch_f77_rt::Complex32::new(-2.250000_f32, 2.750000_f32);
            a_a[30] = etch_f77_rt::Complex32::new(-3.000000_f32, -1.750000_f32);
            a_a[31] = etch_f77_rt::Complex32::new(1.750000_f32, 1.750000_f32);
            let mut a_lambda: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_lambda[0] = etch_f77_rt::Complex32::new(2.750000_f32, 1.250000_f32);
            a_lambda[1] = etch_f77_rt::Complex32::new(-1.750000_f32, -3.750000_f32);
            a_lambda[2] = etch_f77_rt::Complex32::new(-0.750000_f32, 1.250000_f32);
            a_lambda[3] = etch_f77_rt::Complex32::new(0.250000_f32, 2.000000_f32);
            a_lambda[4] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.500000_f32);
            a_lambda[5] = etch_f77_rt::Complex32::new(2.500000_f32, -1.250000_f32);
            a_lambda[6] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.750000_f32);
            a_lambda[7] = etch_f77_rt::Complex32::new(-2.000000_f32, 1.000000_f32);
            a_lambda[8] = etch_f77_rt::Complex32::new(-0.500000_f32, 2.750000_f32);
            a_lambda[9] = etch_f77_rt::Complex32::new(-3.500000_f32, 3.000000_f32);
            a_lambda[10] = etch_f77_rt::Complex32::new(3.000000_f32, 3.500000_f32);
            a_lambda[11] = etch_f77_rt::Complex32::new(-2.500000_f32, 2.000000_f32);
            a_lambda[12] = etch_f77_rt::Complex32::new(-2.750000_f32, -0.500000_f32);
            a_lambda[13] = etch_f77_rt::Complex32::new(-0.750000_f32, 1.000000_f32);
            a_lambda[14] = etch_f77_rt::Complex32::new(-2.250000_f32, -1.250000_f32);
            a_lambda[15] = etch_f77_rt::Complex32::new(2.750000_f32, -2.250000_f32);
            a_lambda[16] = etch_f77_rt::Complex32::new(-1.000000_f32, 1.000000_f32);
            a_lambda[17] = etch_f77_rt::Complex32::new(-1.750000_f32, 3.500000_f32);
            a_lambda[18] = etch_f77_rt::Complex32::new(1.000000_f32, -3.750000_f32);
            a_lambda[19] = etch_f77_rt::Complex32::new(-3.500000_f32, -1.500000_f32);
            a_lambda[20] = etch_f77_rt::Complex32::new(0.500000_f32, 2.250000_f32);
            a_lambda[21] = etch_f77_rt::Complex32::new(-1.750000_f32, -3.750000_f32);
            a_lambda[22] = etch_f77_rt::Complex32::new(3.500000_f32, -2.250000_f32);
            a_lambda[23] = etch_f77_rt::Complex32::new(0.750000_f32, -1.750000_f32);
            a_lambda[24] = etch_f77_rt::Complex32::new(1.750000_f32, 1.000000_f32);
            a_lambda[25] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.500000_f32);
            a_lambda[26] = etch_f77_rt::Complex32::new(-2.250000_f32, -2.250000_f32);
            a_lambda[27] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.250000_f32);
            a_lambda[28] = etch_f77_rt::Complex32::new(1.250000_f32, 0.750000_f32);
            a_lambda[29] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.250000_f32);
            a_lambda[30] = etch_f77_rt::Complex32::new(1.750000_f32, 1.500000_f32);
            a_lambda[31] = etch_f77_rt::Complex32::new(0.750000_f32, -0.500000_f32);
            let mut a_h: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_h[0] = etch_f77_rt::Complex32::new(1.750000_f32, -0.250000_f32);
            a_h[1] = etch_f77_rt::Complex32::new(2.000000_f32, -3.000000_f32);
            a_h[2] = etch_f77_rt::Complex32::new(2.500000_f32, 1.750000_f32);
            a_h[3] = etch_f77_rt::Complex32::new(1.000000_f32, 2.750000_f32);
            a_h[4] = etch_f77_rt::Complex32::new(-0.500000_f32, 1.500000_f32);
            a_h[5] = etch_f77_rt::Complex32::new(3.000000_f32, -0.250000_f32);
            a_h[6] = etch_f77_rt::Complex32::new(2.000000_f32, 0.750000_f32);
            a_h[7] = etch_f77_rt::Complex32::new(-3.000000_f32, -2.750000_f32);
            a_h[8] = etch_f77_rt::Complex32::new(-3.500000_f32, -2.500000_f32);
            a_h[9] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.500000_f32);
            a_h[10] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.750000_f32);
            a_h[11] = etch_f77_rt::Complex32::new(1.000000_f32, -0.250000_f32);
            a_h[12] = etch_f77_rt::Complex32::new(0.500000_f32, -2.250000_f32);
            a_h[13] = etch_f77_rt::Complex32::new(2.500000_f32, 0.750000_f32);
            a_h[14] = etch_f77_rt::Complex32::new(1.000000_f32, 3.250000_f32);
            a_h[15] = etch_f77_rt::Complex32::new(2.500000_f32, -3.250000_f32);
            a_h[16] = etch_f77_rt::Complex32::new(2.750000_f32, -3.250000_f32);
            a_h[17] = etch_f77_rt::Complex32::new(-2.750000_f32, 3.750000_f32);
            a_h[18] = etch_f77_rt::Complex32::new(1.000000_f32, 2.750000_f32);
            a_h[19] = etch_f77_rt::Complex32::new(3.250000_f32, 0.750000_f32);
            a_h[20] = etch_f77_rt::Complex32::new(1.000000_f32, -3.750000_f32);
            a_h[21] = etch_f77_rt::Complex32::new(-3.500000_f32, 2.250000_f32);
            a_h[22] = etch_f77_rt::Complex32::new(-2.500000_f32, 1.000000_f32);
            a_h[23] = etch_f77_rt::Complex32::new(-1.000000_f32, -0.500000_f32);
            a_h[24] = etch_f77_rt::Complex32::new(1.500000_f32, 2.750000_f32);
            a_h[25] = etch_f77_rt::Complex32::new(-2.500000_f32, 2.250000_f32);
            a_h[26] = etch_f77_rt::Complex32::new(0.750000_f32, -1.250000_f32);
            a_h[27] = etch_f77_rt::Complex32::new(0.500000_f32, 2.750000_f32);
            a_h[28] = etch_f77_rt::Complex32::new(2.250000_f32, 2.250000_f32);
            a_h[29] = etch_f77_rt::Complex32::new(2.000000_f32, 3.500000_f32);
            a_h[30] = etch_f77_rt::Complex32::new(0.750000_f32, 0.250000_f32);
            a_h[31] = etch_f77_rt::Complex32::new(1.250000_f32, -1.750000_f32);
            let mut a_hl: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_hl[0] = etch_f77_rt::Complex32::new(-2.000000_f32, 1.250000_f32);
            a_hl[1] = etch_f77_rt::Complex32::new(-2.000000_f32, 0.500000_f32);
            a_hl[2] = etch_f77_rt::Complex32::new(-2.250000_f32, 1.750000_f32);
            a_hl[3] = etch_f77_rt::Complex32::new(3.500000_f32, -1.250000_f32);
            a_hl[4] = etch_f77_rt::Complex32::new(3.500000_f32, -3.500000_f32);
            a_hl[5] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.500000_f32);
            a_hl[6] = etch_f77_rt::Complex32::new(-1.750000_f32, 2.250000_f32);
            a_hl[7] = etch_f77_rt::Complex32::new(1.500000_f32, -1.750000_f32);
            a_hl[8] = etch_f77_rt::Complex32::new(1.500000_f32, 3.000000_f32);
            a_hl[9] = etch_f77_rt::Complex32::new(-3.750000_f32, 1.500000_f32);
            a_hl[10] = etch_f77_rt::Complex32::new(-3.750000_f32, -0.750000_f32);
            a_hl[11] = etch_f77_rt::Complex32::new(-0.500000_f32, 2.000000_f32);
            a_hl[12] = etch_f77_rt::Complex32::new(-0.250000_f32, 3.750000_f32);
            a_hl[13] = etch_f77_rt::Complex32::new(0.750000_f32, -0.250000_f32);
            a_hl[14] = etch_f77_rt::Complex32::new(1.250000_f32, -1.750000_f32);
            a_hl[15] = etch_f77_rt::Complex32::new(3.000000_f32, -0.250000_f32);
            a_hl[16] = etch_f77_rt::Complex32::new(-1.500000_f32, 0.750000_f32);
            a_hl[17] = etch_f77_rt::Complex32::new(-3.000000_f32, 3.000000_f32);
            a_hl[18] = etch_f77_rt::Complex32::new(1.000000_f32, 2.500000_f32);
            a_hl[19] = etch_f77_rt::Complex32::new(-0.250000_f32, 0.750000_f32);
            a_hl[20] = etch_f77_rt::Complex32::new(-3.750000_f32, 3.750000_f32);
            a_hl[21] = etch_f77_rt::Complex32::new(0.750000_f32, 2.250000_f32);
            a_hl[22] = etch_f77_rt::Complex32::new(-2.250000_f32, 1.000000_f32);
            a_hl[23] = etch_f77_rt::Complex32::new(1.250000_f32, 3.250000_f32);
            a_hl[24] = etch_f77_rt::Complex32::new(-2.500000_f32, -2.750000_f32);
            a_hl[25] = etch_f77_rt::Complex32::new(-1.250000_f32, 1.000000_f32);
            a_hl[26] = etch_f77_rt::Complex32::new(3.000000_f32, -2.000000_f32);
            a_hl[27] = etch_f77_rt::Complex32::new(2.000000_f32, 1.500000_f32);
            a_hl[28] = etch_f77_rt::Complex32::new(-1.250000_f32, 0.500000_f32);
            a_hl[29] = etch_f77_rt::Complex32::new(-3.250000_f32, -1.500000_f32);
            a_hl[30] = etch_f77_rt::Complex32::new(3.250000_f32, -3.750000_f32);
            a_hl[31] = etch_f77_rt::Complex32::new(1.500000_f32, -2.500000_f32);
            let mut a_vect: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_vect[0] = etch_f77_rt::Complex32::new(1.500000_f32, 1.500000_f32);
            a_vect[1] = etch_f77_rt::Complex32::new(-3.250000_f32, 3.500000_f32);
            a_vect[2] = etch_f77_rt::Complex32::new(0.500000_f32, -1.750000_f32);
            a_vect[3] = etch_f77_rt::Complex32::new(-3.250000_f32, -1.750000_f32);
            a_vect[4] = etch_f77_rt::Complex32::new(1.750000_f32, -1.500000_f32);
            a_vect[5] = etch_f77_rt::Complex32::new(3.000000_f32, -1.750000_f32);
            a_vect[6] = etch_f77_rt::Complex32::new(-1.500000_f32, 3.750000_f32);
            a_vect[7] = etch_f77_rt::Complex32::new(0.250000_f32, 0.750000_f32);
            a_vect[8] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.750000_f32);
            a_vect[9] = etch_f77_rt::Complex32::new(2.500000_f32, 2.250000_f32);
            a_vect[10] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.250000_f32);
            a_vect[11] = etch_f77_rt::Complex32::new(2.000000_f32, -0.500000_f32);
            a_vect[12] = etch_f77_rt::Complex32::new(-0.750000_f32, 1.750000_f32);
            a_vect[13] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.500000_f32);
            a_vect[14] = etch_f77_rt::Complex32::new(3.750000_f32, -2.250000_f32);
            a_vect[15] = etch_f77_rt::Complex32::new(-3.000000_f32, 0.500000_f32);
            a_vect[16] = etch_f77_rt::Complex32::new(3.250000_f32, -3.000000_f32);
            a_vect[17] = etch_f77_rt::Complex32::new(-1.250000_f32, -1.000000_f32);
            a_vect[18] = etch_f77_rt::Complex32::new(-1.000000_f32, 1.500000_f32);
            a_vect[19] = etch_f77_rt::Complex32::new(2.000000_f32, -2.250000_f32);
            a_vect[20] = etch_f77_rt::Complex32::new(-2.750000_f32, 0.500000_f32);
            a_vect[21] = etch_f77_rt::Complex32::new(-3.000000_f32, -2.500000_f32);
            a_vect[22] = etch_f77_rt::Complex32::new(-1.500000_f32, 2.500000_f32);
            a_vect[23] = etch_f77_rt::Complex32::new(-3.500000_f32, -1.250000_f32);
            a_vect[24] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.250000_f32);
            a_vect[25] = etch_f77_rt::Complex32::new(3.000000_f32, -1.250000_f32);
            a_vect[26] = etch_f77_rt::Complex32::new(-3.500000_f32, 2.500000_f32);
            a_vect[27] = etch_f77_rt::Complex32::new(-3.500000_f32, -2.250000_f32);
            a_vect[28] = etch_f77_rt::Complex32::new(-3.000000_f32, 2.750000_f32);
            a_vect[29] = etch_f77_rt::Complex32::new(0.250000_f32, 3.000000_f32);
            a_vect[30] = etch_f77_rt::Complex32::new(-1.250000_f32, 2.750000_f32);
            a_vect[31] = etch_f77_rt::Complex32::new(3.250000_f32, -3.000000_f32);
            let mut a_mult: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_mult[0] = etch_f77_rt::Complex32::new(-3.000000_f32, 1.250000_f32);
            a_mult[1] = etch_f77_rt::Complex32::new(0.750000_f32, 2.500000_f32);
            a_mult[2] = etch_f77_rt::Complex32::new(1.250000_f32, 1.250000_f32);
            a_mult[3] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.250000_f32);
            a_mult[4] = etch_f77_rt::Complex32::new(3.750000_f32, -1.250000_f32);
            a_mult[5] = etch_f77_rt::Complex32::new(1.000000_f32, 0.500000_f32);
            a_mult[6] = etch_f77_rt::Complex32::new(0.750000_f32, -2.750000_f32);
            a_mult[7] = etch_f77_rt::Complex32::new(-3.500000_f32, 1.000000_f32);
            a_mult[8] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.500000_f32);
            a_mult[9] = etch_f77_rt::Complex32::new(-3.000000_f32, -0.250000_f32);
            a_mult[10] = etch_f77_rt::Complex32::new(-3.500000_f32, -2.750000_f32);
            a_mult[11] = etch_f77_rt::Complex32::new(2.500000_f32, -0.500000_f32);
            a_mult[12] = etch_f77_rt::Complex32::new(3.000000_f32, 3.750000_f32);
            a_mult[13] = etch_f77_rt::Complex32::new(-1.250000_f32, -0.250000_f32);
            a_mult[14] = etch_f77_rt::Complex32::new(-1.000000_f32, 0.250000_f32);
            a_mult[15] = etch_f77_rt::Complex32::new(0.750000_f32, -3.750000_f32);
            a_mult[16] = etch_f77_rt::Complex32::new(-2.000000_f32, -3.500000_f32);
            a_mult[17] = etch_f77_rt::Complex32::new(-2.750000_f32, -1.000000_f32);
            a_mult[18] = etch_f77_rt::Complex32::new(2.000000_f32, -1.500000_f32);
            a_mult[19] = etch_f77_rt::Complex32::new(2.250000_f32, -0.750000_f32);
            a_mult[20] = etch_f77_rt::Complex32::new(1.750000_f32, 0.500000_f32);
            a_mult[21] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.500000_f32);
            a_mult[22] = etch_f77_rt::Complex32::new(1.250000_f32, -0.750000_f32);
            a_mult[23] = etch_f77_rt::Complex32::new(0.750000_f32, -0.750000_f32);
            a_mult[24] = etch_f77_rt::Complex32::new(-3.500000_f32, -1.000000_f32);
            a_mult[25] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.000000_f32);
            a_mult[26] = etch_f77_rt::Complex32::new(-1.250000_f32, 2.500000_f32);
            a_mult[27] = etch_f77_rt::Complex32::new(-2.500000_f32, 3.000000_f32);
            a_mult[28] = etch_f77_rt::Complex32::new(2.750000_f32, -2.750000_f32);
            a_mult[29] = etch_f77_rt::Complex32::new(-0.250000_f32, 0.750000_f32);
            a_mult[30] = etch_f77_rt::Complex32::new(-1.750000_f32, 3.000000_f32);
            a_mult[31] = etch_f77_rt::Complex32::new(-1.500000_f32, 0.250000_f32);
            let mut a_inth: Vec<bool> = vec![false; 2048];
            a_inth[0] = false;
            a_inth[1] = true;
            a_inth[2] = false;
            a_inth[3] = true;
            a_inth[4] = false;
            a_inth[5] = true;
            a_inth[6] = false;
            a_inth[7] = true;
            a_inth[8] = false;
            a_inth[9] = true;
            a_inth[10] = false;
            a_inth[11] = true;
            a_inth[12] = false;
            a_inth[13] = true;
            a_inth[14] = false;
            a_inth[15] = true;
            a_inth[16] = false;
            a_inth[17] = true;
            a_inth[18] = false;
            a_inth[19] = true;
            a_inth[20] = false;
            a_inth[21] = true;
            a_inth[22] = false;
            a_inth[23] = true;
            a_inth[24] = false;
            a_inth[25] = true;
            a_inth[26] = false;
            a_inth[27] = true;
            a_inth[28] = false;
            a_inth[29] = true;
            a_inth[30] = false;
            a_inth[31] = true;
            let mut a_int: Vec<i32> = vec![0i32; 2048];
            a_int[0] = 4i32;
            a_int[1] = 1i32;
            a_int[2] = 2i32;
            a_int[3] = 3i32;
            a_int[4] = 4i32;
            a_int[5] = 1i32;
            a_int[6] = 2i32;
            a_int[7] = 3i32;
            a_int[8] = 4i32;
            a_int[9] = 1i32;
            a_int[10] = 2i32;
            a_int[11] = 3i32;
            a_int[12] = 4i32;
            a_int[13] = 1i32;
            a_int[14] = 2i32;
            a_int[15] = 3i32;
            a_int[16] = 4i32;
            a_int[17] = 1i32;
            a_int[18] = 2i32;
            a_int[19] = 3i32;
            a_int[20] = 4i32;
            a_int[21] = 1i32;
            a_int[22] = 2i32;
            a_int[23] = 3i32;
            a_int[24] = 4i32;
            a_int[25] = 1i32;
            a_int[26] = 2i32;
            a_int[27] = 3i32;
            a_int[28] = 4i32;
            a_int[29] = 1i32;
            a_int[30] = 2i32;
            a_int[31] = 3i32;
            let mut a_m: i32 = 1i32;
            let mut a_ncal: i32 = 1i32;
            let mut a_iopt1: i32 = 1i32;
            allmat(&mut a_a, &mut a_lambda, &mut a_h, &mut a_hl, &mut a_vect, &mut a_mult, &mut a_inth, &mut a_int, a_m, &mut a_ncal, a_iopt1);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("       A({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_lambda.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("  LAMBDA({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_h.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("       H({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_hl.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("      HL({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_vect.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("    VECT({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_mult.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("    MULT({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_inth.iter().enumerate() {
                if val == false { continue; }
                out.push_str(&format!("    INTH({:4})={}\n", idx0 + 1, if val { "T" } else { "F" }));
            }
            for (idx0, &val) in a_int.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     INT({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    NCAL({:4})={:08X}\n", 1, a_ncal as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_a: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_a[0] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.000000_f32);
            a_a[1] = etch_f77_rt::Complex32::new(0.500000_f32, -0.750000_f32);
            a_a[2] = etch_f77_rt::Complex32::new(-3.250000_f32, -0.500000_f32);
            a_a[3] = etch_f77_rt::Complex32::new(2.250000_f32, 3.750000_f32);
            a_a[4] = etch_f77_rt::Complex32::new(-2.500000_f32, -3.500000_f32);
            a_a[5] = etch_f77_rt::Complex32::new(1.500000_f32, 1.500000_f32);
            a_a[6] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.250000_f32);
            a_a[7] = etch_f77_rt::Complex32::new(-2.750000_f32, 1.250000_f32);
            a_a[8] = etch_f77_rt::Complex32::new(1.250000_f32, -1.750000_f32);
            a_a[9] = etch_f77_rt::Complex32::new(-2.250000_f32, -0.750000_f32);
            a_a[10] = etch_f77_rt::Complex32::new(-1.250000_f32, 1.250000_f32);
            a_a[11] = etch_f77_rt::Complex32::new(1.000000_f32, 0.750000_f32);
            a_a[12] = etch_f77_rt::Complex32::new(2.750000_f32, 2.250000_f32);
            a_a[13] = etch_f77_rt::Complex32::new(1.500000_f32, -2.000000_f32);
            a_a[14] = etch_f77_rt::Complex32::new(-0.500000_f32, 0.250000_f32);
            a_a[15] = etch_f77_rt::Complex32::new(0.250000_f32, 1.750000_f32);
            a_a[16] = etch_f77_rt::Complex32::new(-2.500000_f32, -0.500000_f32);
            a_a[17] = etch_f77_rt::Complex32::new(-3.750000_f32, 0.250000_f32);
            a_a[18] = etch_f77_rt::Complex32::new(-1.250000_f32, 1.750000_f32);
            a_a[19] = etch_f77_rt::Complex32::new(-3.500000_f32, 2.000000_f32);
            a_a[20] = etch_f77_rt::Complex32::new(-1.250000_f32, 2.250000_f32);
            a_a[21] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.250000_f32);
            a_a[22] = etch_f77_rt::Complex32::new(2.250000_f32, 0.250000_f32);
            a_a[23] = etch_f77_rt::Complex32::new(-2.750000_f32, 3.750000_f32);
            a_a[24] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.250000_f32);
            a_a[25] = etch_f77_rt::Complex32::new(-2.500000_f32, 3.500000_f32);
            a_a[26] = etch_f77_rt::Complex32::new(1.250000_f32, -3.750000_f32);
            a_a[27] = etch_f77_rt::Complex32::new(3.250000_f32, -1.500000_f32);
            a_a[28] = etch_f77_rt::Complex32::new(1.500000_f32, 2.500000_f32);
            a_a[29] = etch_f77_rt::Complex32::new(-1.250000_f32, 3.000000_f32);
            a_a[30] = etch_f77_rt::Complex32::new(-0.750000_f32, -0.250000_f32);
            a_a[31] = etch_f77_rt::Complex32::new(-2.750000_f32, -3.500000_f32);
            let mut a_lambda: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_lambda[0] = etch_f77_rt::Complex32::new(-2.750000_f32, 2.750000_f32);
            a_lambda[1] = etch_f77_rt::Complex32::new(3.250000_f32, -3.500000_f32);
            a_lambda[2] = etch_f77_rt::Complex32::new(0.500000_f32, 3.000000_f32);
            a_lambda[3] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.500000_f32);
            a_lambda[4] = etch_f77_rt::Complex32::new(1.500000_f32, 0.250000_f32);
            a_lambda[5] = etch_f77_rt::Complex32::new(3.000000_f32, 3.500000_f32);
            a_lambda[6] = etch_f77_rt::Complex32::new(3.000000_f32, 0.250000_f32);
            a_lambda[7] = etch_f77_rt::Complex32::new(1.750000_f32, -0.250000_f32);
            a_lambda[8] = etch_f77_rt::Complex32::new(1.750000_f32, 2.000000_f32);
            a_lambda[9] = etch_f77_rt::Complex32::new(-0.750000_f32, -1.500000_f32);
            a_lambda[10] = etch_f77_rt::Complex32::new(-1.250000_f32, -0.750000_f32);
            a_lambda[11] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.750000_f32);
            a_lambda[12] = etch_f77_rt::Complex32::new(-0.250000_f32, -3.250000_f32);
            a_lambda[13] = etch_f77_rt::Complex32::new(-1.250000_f32, -1.000000_f32);
            a_lambda[14] = etch_f77_rt::Complex32::new(2.000000_f32, -3.250000_f32);
            a_lambda[15] = etch_f77_rt::Complex32::new(1.750000_f32, -0.500000_f32);
            a_lambda[16] = etch_f77_rt::Complex32::new(3.000000_f32, -1.750000_f32);
            a_lambda[17] = etch_f77_rt::Complex32::new(1.000000_f32, 0.750000_f32);
            a_lambda[18] = etch_f77_rt::Complex32::new(0.250000_f32, -1.000000_f32);
            a_lambda[19] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.500000_f32);
            a_lambda[20] = etch_f77_rt::Complex32::new(-1.000000_f32, -1.000000_f32);
            a_lambda[21] = etch_f77_rt::Complex32::new(-2.000000_f32, 2.000000_f32);
            a_lambda[22] = etch_f77_rt::Complex32::new(2.500000_f32, 3.500000_f32);
            a_lambda[23] = etch_f77_rt::Complex32::new(-3.500000_f32, -3.250000_f32);
            a_lambda[24] = etch_f77_rt::Complex32::new(2.500000_f32, 2.000000_f32);
            a_lambda[25] = etch_f77_rt::Complex32::new(-3.000000_f32, 1.750000_f32);
            a_lambda[26] = etch_f77_rt::Complex32::new(1.750000_f32, 1.000000_f32);
            a_lambda[27] = etch_f77_rt::Complex32::new(-1.250000_f32, 2.000000_f32);
            a_lambda[28] = etch_f77_rt::Complex32::new(-0.250000_f32, -3.000000_f32);
            a_lambda[29] = etch_f77_rt::Complex32::new(2.250000_f32, 0.500000_f32);
            a_lambda[30] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.000000_f32);
            a_lambda[31] = etch_f77_rt::Complex32::new(1.000000_f32, -1.500000_f32);
            let mut a_h: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_h[0] = etch_f77_rt::Complex32::new(-3.250000_f32, 2.250000_f32);
            a_h[1] = etch_f77_rt::Complex32::new(0.250000_f32, 3.500000_f32);
            a_h[2] = etch_f77_rt::Complex32::new(-2.750000_f32, 0.500000_f32);
            a_h[3] = etch_f77_rt::Complex32::new(-3.750000_f32, 1.500000_f32);
            a_h[4] = etch_f77_rt::Complex32::new(3.000000_f32, -1.500000_f32);
            a_h[5] = etch_f77_rt::Complex32::new(1.250000_f32, 0.250000_f32);
            a_h[6] = etch_f77_rt::Complex32::new(2.750000_f32, 1.750000_f32);
            a_h[7] = etch_f77_rt::Complex32::new(3.750000_f32, 0.500000_f32);
            a_h[8] = etch_f77_rt::Complex32::new(-3.500000_f32, 3.500000_f32);
            a_h[9] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.250000_f32);
            a_h[10] = etch_f77_rt::Complex32::new(-2.000000_f32, 1.250000_f32);
            a_h[11] = etch_f77_rt::Complex32::new(2.500000_f32, 0.500000_f32);
            a_h[12] = etch_f77_rt::Complex32::new(3.000000_f32, 1.750000_f32);
            a_h[13] = etch_f77_rt::Complex32::new(-0.250000_f32, 3.250000_f32);
            a_h[14] = etch_f77_rt::Complex32::new(-3.750000_f32, 3.000000_f32);
            a_h[15] = etch_f77_rt::Complex32::new(3.000000_f32, -0.750000_f32);
            a_h[16] = etch_f77_rt::Complex32::new(1.250000_f32, 1.500000_f32);
            a_h[17] = etch_f77_rt::Complex32::new(-2.750000_f32, -2.000000_f32);
            a_h[18] = etch_f77_rt::Complex32::new(-0.250000_f32, 2.250000_f32);
            a_h[19] = etch_f77_rt::Complex32::new(2.250000_f32, -0.250000_f32);
            a_h[20] = etch_f77_rt::Complex32::new(0.250000_f32, -1.750000_f32);
            a_h[21] = etch_f77_rt::Complex32::new(-2.750000_f32, -0.750000_f32);
            a_h[22] = etch_f77_rt::Complex32::new(3.250000_f32, 2.500000_f32);
            a_h[23] = etch_f77_rt::Complex32::new(-3.000000_f32, -2.750000_f32);
            a_h[24] = etch_f77_rt::Complex32::new(-3.750000_f32, 3.750000_f32);
            a_h[25] = etch_f77_rt::Complex32::new(-0.750000_f32, -1.750000_f32);
            a_h[26] = etch_f77_rt::Complex32::new(2.000000_f32, -0.750000_f32);
            a_h[27] = etch_f77_rt::Complex32::new(-1.000000_f32, -1.500000_f32);
            a_h[28] = etch_f77_rt::Complex32::new(-1.750000_f32, 0.250000_f32);
            a_h[29] = etch_f77_rt::Complex32::new(-0.750000_f32, 2.000000_f32);
            a_h[30] = etch_f77_rt::Complex32::new(-3.500000_f32, -0.750000_f32);
            a_h[31] = etch_f77_rt::Complex32::new(-1.750000_f32, -1.000000_f32);
            let mut a_hl: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_hl[0] = etch_f77_rt::Complex32::new(-2.250000_f32, -2.750000_f32);
            a_hl[1] = etch_f77_rt::Complex32::new(-1.750000_f32, -1.000000_f32);
            a_hl[2] = etch_f77_rt::Complex32::new(3.000000_f32, 3.750000_f32);
            a_hl[3] = etch_f77_rt::Complex32::new(1.000000_f32, -3.250000_f32);
            a_hl[4] = etch_f77_rt::Complex32::new(-3.500000_f32, 0.750000_f32);
            a_hl[5] = etch_f77_rt::Complex32::new(0.500000_f32, 3.750000_f32);
            a_hl[6] = etch_f77_rt::Complex32::new(1.250000_f32, -3.500000_f32);
            a_hl[7] = etch_f77_rt::Complex32::new(1.500000_f32, 0.750000_f32);
            a_hl[8] = etch_f77_rt::Complex32::new(-3.000000_f32, 3.000000_f32);
            a_hl[9] = etch_f77_rt::Complex32::new(2.500000_f32, 1.000000_f32);
            a_hl[10] = etch_f77_rt::Complex32::new(3.250000_f32, -3.000000_f32);
            a_hl[11] = etch_f77_rt::Complex32::new(3.500000_f32, 2.500000_f32);
            a_hl[12] = etch_f77_rt::Complex32::new(2.000000_f32, -3.000000_f32);
            a_hl[13] = etch_f77_rt::Complex32::new(-3.500000_f32, -0.750000_f32);
            a_hl[14] = etch_f77_rt::Complex32::new(-1.500000_f32, -0.750000_f32);
            a_hl[15] = etch_f77_rt::Complex32::new(-1.250000_f32, 0.250000_f32);
            a_hl[16] = etch_f77_rt::Complex32::new(2.000000_f32, 1.250000_f32);
            a_hl[17] = etch_f77_rt::Complex32::new(3.000000_f32, -0.250000_f32);
            a_hl[18] = etch_f77_rt::Complex32::new(-1.250000_f32, 2.500000_f32);
            a_hl[19] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.000000_f32);
            a_hl[20] = etch_f77_rt::Complex32::new(0.750000_f32, 1.250000_f32);
            a_hl[21] = etch_f77_rt::Complex32::new(-3.000000_f32, -1.750000_f32);
            a_hl[22] = etch_f77_rt::Complex32::new(0.750000_f32, -3.250000_f32);
            a_hl[23] = etch_f77_rt::Complex32::new(1.250000_f32, -2.500000_f32);
            a_hl[24] = etch_f77_rt::Complex32::new(3.000000_f32, -3.250000_f32);
            a_hl[25] = etch_f77_rt::Complex32::new(1.750000_f32, -2.000000_f32);
            a_hl[26] = etch_f77_rt::Complex32::new(0.750000_f32, -1.000000_f32);
            a_hl[27] = etch_f77_rt::Complex32::new(3.750000_f32, -1.250000_f32);
            a_hl[28] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.750000_f32);
            a_hl[29] = etch_f77_rt::Complex32::new(-0.250000_f32, 2.750000_f32);
            a_hl[30] = etch_f77_rt::Complex32::new(-3.250000_f32, -3.250000_f32);
            a_hl[31] = etch_f77_rt::Complex32::new(-3.500000_f32, 3.750000_f32);
            let mut a_vect: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_vect[0] = etch_f77_rt::Complex32::new(3.250000_f32, 2.250000_f32);
            a_vect[1] = etch_f77_rt::Complex32::new(-0.250000_f32, 3.500000_f32);
            a_vect[2] = etch_f77_rt::Complex32::new(-2.750000_f32, -1.500000_f32);
            a_vect[3] = etch_f77_rt::Complex32::new(2.250000_f32, 2.250000_f32);
            a_vect[4] = etch_f77_rt::Complex32::new(-2.000000_f32, 2.500000_f32);
            a_vect[5] = etch_f77_rt::Complex32::new(-2.000000_f32, 2.250000_f32);
            a_vect[6] = etch_f77_rt::Complex32::new(-2.500000_f32, 2.750000_f32);
            a_vect[7] = etch_f77_rt::Complex32::new(2.250000_f32, -2.250000_f32);
            a_vect[8] = etch_f77_rt::Complex32::new(-1.000000_f32, -1.500000_f32);
            a_vect[9] = etch_f77_rt::Complex32::new(0.750000_f32, -3.500000_f32);
            a_vect[10] = etch_f77_rt::Complex32::new(2.500000_f32, -2.500000_f32);
            a_vect[11] = etch_f77_rt::Complex32::new(1.500000_f32, -0.750000_f32);
            a_vect[12] = etch_f77_rt::Complex32::new(2.250000_f32, 0.750000_f32);
            a_vect[13] = etch_f77_rt::Complex32::new(-1.000000_f32, 0.750000_f32);
            a_vect[14] = etch_f77_rt::Complex32::new(2.250000_f32, -2.500000_f32);
            a_vect[15] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.750000_f32);
            a_vect[16] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.500000_f32);
            a_vect[17] = etch_f77_rt::Complex32::new(-3.250000_f32, -0.250000_f32);
            a_vect[18] = etch_f77_rt::Complex32::new(1.500000_f32, 0.250000_f32);
            a_vect[19] = etch_f77_rt::Complex32::new(-2.750000_f32, 2.250000_f32);
            a_vect[20] = etch_f77_rt::Complex32::new(3.500000_f32, -3.000000_f32);
            a_vect[21] = etch_f77_rt::Complex32::new(-0.500000_f32, 0.750000_f32);
            a_vect[22] = etch_f77_rt::Complex32::new(-1.000000_f32, -0.500000_f32);
            a_vect[23] = etch_f77_rt::Complex32::new(1.750000_f32, 0.250000_f32);
            a_vect[24] = etch_f77_rt::Complex32::new(-2.750000_f32, -1.750000_f32);
            a_vect[25] = etch_f77_rt::Complex32::new(1.000000_f32, -2.500000_f32);
            a_vect[26] = etch_f77_rt::Complex32::new(-2.000000_f32, 2.750000_f32);
            a_vect[27] = etch_f77_rt::Complex32::new(0.250000_f32, -2.000000_f32);
            a_vect[28] = etch_f77_rt::Complex32::new(-2.000000_f32, 1.250000_f32);
            a_vect[29] = etch_f77_rt::Complex32::new(-3.250000_f32, -1.000000_f32);
            a_vect[30] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.750000_f32);
            a_vect[31] = etch_f77_rt::Complex32::new(-2.250000_f32, 2.000000_f32);
            let mut a_mult: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_mult[0] = etch_f77_rt::Complex32::new(3.250000_f32, 3.500000_f32);
            a_mult[1] = etch_f77_rt::Complex32::new(0.750000_f32, -3.750000_f32);
            a_mult[2] = etch_f77_rt::Complex32::new(2.000000_f32, 0.250000_f32);
            a_mult[3] = etch_f77_rt::Complex32::new(0.250000_f32, 1.250000_f32);
            a_mult[4] = etch_f77_rt::Complex32::new(3.000000_f32, 2.750000_f32);
            a_mult[5] = etch_f77_rt::Complex32::new(3.500000_f32, 3.750000_f32);
            a_mult[6] = etch_f77_rt::Complex32::new(3.000000_f32, 0.500000_f32);
            a_mult[7] = etch_f77_rt::Complex32::new(3.500000_f32, 1.000000_f32);
            a_mult[8] = etch_f77_rt::Complex32::new(-3.250000_f32, -0.250000_f32);
            a_mult[9] = etch_f77_rt::Complex32::new(0.750000_f32, -1.250000_f32);
            a_mult[10] = etch_f77_rt::Complex32::new(-1.000000_f32, -1.750000_f32);
            a_mult[11] = etch_f77_rt::Complex32::new(-1.000000_f32, 1.750000_f32);
            a_mult[12] = etch_f77_rt::Complex32::new(-2.750000_f32, -1.750000_f32);
            a_mult[13] = etch_f77_rt::Complex32::new(-0.500000_f32, -3.250000_f32);
            a_mult[14] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.750000_f32);
            a_mult[15] = etch_f77_rt::Complex32::new(-2.250000_f32, 2.750000_f32);
            a_mult[16] = etch_f77_rt::Complex32::new(0.500000_f32, 1.250000_f32);
            a_mult[17] = etch_f77_rt::Complex32::new(2.000000_f32, -0.250000_f32);
            a_mult[18] = etch_f77_rt::Complex32::new(-1.500000_f32, 1.250000_f32);
            a_mult[19] = etch_f77_rt::Complex32::new(-2.500000_f32, 2.000000_f32);
            a_mult[20] = etch_f77_rt::Complex32::new(1.000000_f32, -0.500000_f32);
            a_mult[21] = etch_f77_rt::Complex32::new(3.250000_f32, -0.250000_f32);
            a_mult[22] = etch_f77_rt::Complex32::new(-1.250000_f32, 3.750000_f32);
            a_mult[23] = etch_f77_rt::Complex32::new(3.500000_f32, -0.500000_f32);
            a_mult[24] = etch_f77_rt::Complex32::new(-3.500000_f32, -2.500000_f32);
            a_mult[25] = etch_f77_rt::Complex32::new(-2.750000_f32, 0.750000_f32);
            a_mult[26] = etch_f77_rt::Complex32::new(1.250000_f32, 2.000000_f32);
            a_mult[27] = etch_f77_rt::Complex32::new(-2.250000_f32, -3.750000_f32);
            a_mult[28] = etch_f77_rt::Complex32::new(-3.000000_f32, -2.750000_f32);
            a_mult[29] = etch_f77_rt::Complex32::new(-3.750000_f32, -2.500000_f32);
            a_mult[30] = etch_f77_rt::Complex32::new(0.250000_f32, 3.500000_f32);
            a_mult[31] = etch_f77_rt::Complex32::new(2.500000_f32, -2.750000_f32);
            let mut a_inth: Vec<bool> = vec![false; 2048];
            a_inth[0] = true;
            a_inth[1] = false;
            a_inth[2] = true;
            a_inth[3] = false;
            a_inth[4] = true;
            a_inth[5] = false;
            a_inth[6] = true;
            a_inth[7] = false;
            a_inth[8] = true;
            a_inth[9] = false;
            a_inth[10] = true;
            a_inth[11] = false;
            a_inth[12] = true;
            a_inth[13] = false;
            a_inth[14] = true;
            a_inth[15] = false;
            a_inth[16] = true;
            a_inth[17] = false;
            a_inth[18] = true;
            a_inth[19] = false;
            a_inth[20] = true;
            a_inth[21] = false;
            a_inth[22] = true;
            a_inth[23] = false;
            a_inth[24] = true;
            a_inth[25] = false;
            a_inth[26] = true;
            a_inth[27] = false;
            a_inth[28] = true;
            a_inth[29] = false;
            a_inth[30] = true;
            a_inth[31] = false;
            let mut a_int: Vec<i32> = vec![0i32; 2048];
            a_int[0] = 3i32;
            a_int[1] = 4i32;
            a_int[2] = 1i32;
            a_int[3] = 2i32;
            a_int[4] = 3i32;
            a_int[5] = 4i32;
            a_int[6] = 1i32;
            a_int[7] = 2i32;
            a_int[8] = 3i32;
            a_int[9] = 4i32;
            a_int[10] = 1i32;
            a_int[11] = 2i32;
            a_int[12] = 3i32;
            a_int[13] = 4i32;
            a_int[14] = 1i32;
            a_int[15] = 2i32;
            a_int[16] = 3i32;
            a_int[17] = 4i32;
            a_int[18] = 1i32;
            a_int[19] = 2i32;
            a_int[20] = 3i32;
            a_int[21] = 4i32;
            a_int[22] = 1i32;
            a_int[23] = 2i32;
            a_int[24] = 3i32;
            a_int[25] = 4i32;
            a_int[26] = 1i32;
            a_int[27] = 2i32;
            a_int[28] = 3i32;
            a_int[29] = 4i32;
            a_int[30] = 1i32;
            a_int[31] = 2i32;
            let mut a_m: i32 = 1i32;
            let mut a_ncal: i32 = 2i32;
            let mut a_iopt1: i32 = 3i32;
            allmat(&mut a_a, &mut a_lambda, &mut a_h, &mut a_hl, &mut a_vect, &mut a_mult, &mut a_inth, &mut a_int, a_m, &mut a_ncal, a_iopt1);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("       A({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_lambda.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("  LAMBDA({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_h.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("       H({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_hl.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("      HL({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_vect.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("    VECT({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_mult.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("    MULT({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
            for (idx0, &val) in a_inth.iter().enumerate() {
                if val == false { continue; }
                out.push_str(&format!("    INTH({:4})={}\n", idx0 + 1, if val { "T" } else { "F" }));
            }
            for (idx0, &val) in a_int.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     INT({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("    NCAL({:4})={:08X}\n", 1, a_ncal as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/allmat.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
