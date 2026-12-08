//! Port of `vendor/nastran95/mis/ateig.f` (`SUBROUTINE ATEIG`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ATEIG`.
pub fn ateig(m: i32, a: &mut [f64], rr: &mut [f64], ri: &mut [f64], iana: &mut [i32], ia: i32, b: &mut [f32], rra: &mut [f32], rri: &mut [f32]) {
    let mut alpha: f64 = 0.0f64;
    let mut cap: f64 = 0.0f64;
    let mut d: f64 = 0.0f64;
    let mut delta: f64 = 0.0f64;
    let mut e10: f64 = 0.0f64;
    let mut e6: f64 = 0.0f64;
    let mut e7: f64 = 0.0f64;
    let mut eps: f64 = 0.0f64;
    let mut eta: f64 = 0.0f64;
    let mut g1: f64 = 0.0f64;
    let mut g2: f64 = 0.0f64;
    let mut g3: f64 = 0.0f64;
    let mut i: i32 = 0i32;
    let mut ii: i32 = 0i32;
    let mut ii1: i32 = 0i32;
    let mut iip: i32 = 0i32;
    let mut ij: i32 = 0i32;
    let mut f_in: i32 = 0i32;
    let mut in1: i32 = 0i32;
    let mut ip: i32 = 0i32;
    let mut ip2j: i32 = 0i32;
    let mut ipi: i32 = 0i32;
    let mut ipip: i32 = 0i32;
    let mut ipip2: i32 = 0i32;
    let mut it: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut ji: i32 = 0i32;
    let mut jip: i32 = 0i32;
    let mut jip2: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut maxit: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut n1: i32 = 0i32;
    let mut n1n: i32 = 0i32;
    let mut n1n1: i32 = 0i32;
    let mut n1n2: i32 = 0i32;
    let mut n2: i32 = 0i32;
    let mut nn: i32 = 0i32;
    let mut nn1: i32 = 0i32;
    let mut np: i32 = 0i32;
    let mut p: i32 = 0i32;
    let mut p1: i32 = 0i32;
    let mut pan: f64 = 0.0f64;
    let mut pan1: f64 = 0.0f64;
    let mut pri: [f64; 2] = [0.0f64; 2];
    let mut prr: [f64; 2] = [0.0f64; 2];
    let mut psi1: f64 = 0.0f64;
    let mut psi2: f64 = 0.0f64;
    let mut q: i32 = 0i32;
    let mut r: f64 = 0.0f64;
    let mut rmod: f64 = 0.0f64;
    let mut s: f64 = 0.0f64;
    let mut t: f64 = 0.0f64;
    let mut u: f64 = 0.0f64;
    let mut v: f64 = 0.0f64;
    let mut __do_end_64: i32 = 0;
    let mut __do_step_64: i32 = 1;
    let mut __do_end_87: i32 = 0;
    let mut __do_step_87: i32 = 1;
    let mut __do_end_101: i32 = 0;
    let mut __do_step_101: i32 = 1;
    let mut __do_end_106: i32 = 0;
    let mut __do_step_106: i32 = 1;
    let mut __do_end_141: i32 = 0;
    let mut __do_step_141: i32 = 1;
    let mut __do_end_157: i32 = 0;
    let mut __do_step_157: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                e7 = (1.0e-8_f32) as f64;
                e6 = (1.0e-6_f32) as f64;
                e10 = (1.0e-10_f32) as f64;
                delta = 0.5_f64;
                maxit = 30;
                // INITIALIZATION
                n = m;
                __label = 20;
            }
            20 => {
                n1 = n-1;
                f_in = n1*ia;
                nn = f_in+n;
                match etch_f77_rt::arith_cmp(n1) {
                    -1 => { __label = 30; }
                    0 => { __label = 1300; }
                    _ => { __label = 30; }
                }
                continue 'dispatch;
            }
            30 => {
                np = n+1;
                // ITERATION COUNTER
                it = 0;
                i = 1;
                let __do_end_75 = 2;
                let __do_step_75 = 1;
                while (__do_step_75 > 0 && i <= __do_end_75) || (__do_step_75 < 0 && i >= __do_end_75) {
                    prr[etch_f77_rt::f_idx(i)] = 0.0_f64;
                    pri[etch_f77_rt::f_idx(i)] = 0.0_f64;
                    i = i + __do_step_75;
                }
                // LAST TWO SUBDIAGONAL ELEMENTS AT THE PREVIOUS ITERATION
                pan = 0.0_f64;
                pan1 = 0.0_f64;
                // ORIGIN SHIFT
                r = 0.0_f64;
                s = 0.0_f64;
                // ROOTS OF THE LOWER MAIN 2 BY 2 SUBMATRIX
                n2 = n1-1;
                in1 = f_in-ia;
                nn1 = in1+n;
                n1n = f_in+n1;
                n1n1 = in1+n1;
                __label = 60;
            }
            60 => {
                t = a[etch_f77_rt::f_idx(n1n1)]-a[etch_f77_rt::f_idx(nn)];
                u = t*t;
                v = 4.0e0_f64*a[etch_f77_rt::f_idx(n1n)]*a[etch_f77_rt::f_idx(nn1)];
                if etch_f77_rt::arith_cmp(f64::abs(v)-u*e7) <= 0 {
                    __label = 100;
                } else {
                    __label = 65;
                }
                continue 'dispatch;
            }
            65 => {
                t = u+v;
                if etch_f77_rt::arith_cmp(f64::abs(t)-f64::max(u, f64::abs(v))*e6) <= 0 {
                    __label = 67;
                } else {
                    __label = 68;
                }
                continue 'dispatch;
            }
            67 => {
                t = 0.0_f64;
                __label = 68;
            }
            68 => {
                u = (a[etch_f77_rt::f_idx(n1n1)]+a[etch_f77_rt::f_idx(nn)])/2.0e0_f64;
                v = f64::sqrt(f64::abs(t))/2.0e0_f64;
                if etch_f77_rt::arith_cmp(t) < 0 {
                    __label = 140;
                } else {
                    __label = 70;
                }
                continue 'dispatch;
            }
            70 => {
                if etch_f77_rt::arith_cmp(u) < 0 {
                    __label = 80;
                } else {
                    __label = 75;
                }
                continue 'dispatch;
            }
            75 => {
                rr[etch_f77_rt::f_idx(n1)] = u+v;
                rr[etch_f77_rt::f_idx(n)] = u-v;
                __label = 130;
                continue 'dispatch;
            }
            80 => {
                rr[etch_f77_rt::f_idx(n1)] = u-v;
                rr[etch_f77_rt::f_idx(n)] = u+v;
                __label = 130;
                continue 'dispatch;
            }
            100 => {
                if etch_f77_rt::arith_cmp(t) < 0 {
                    __label = 120;
                } else {
                    __label = 110;
                }
                continue 'dispatch;
            }
            110 => {
                rr[etch_f77_rt::f_idx(n1)] = a[etch_f77_rt::f_idx(n1n1)];
                rr[etch_f77_rt::f_idx(n)] = a[etch_f77_rt::f_idx(nn)];
                __label = 130;
                continue 'dispatch;
            }
            120 => {
                rr[etch_f77_rt::f_idx(n1)] = a[etch_f77_rt::f_idx(nn)];
                rr[etch_f77_rt::f_idx(n)] = a[etch_f77_rt::f_idx(n1n1)];
                __label = 130;
            }
            130 => {
                ri[etch_f77_rt::f_idx(n)] = 0.0_f64;
                ri[etch_f77_rt::f_idx(n1)] = 0.0_f64;
                __label = 160;
                continue 'dispatch;
            }
            140 => {
                rr[etch_f77_rt::f_idx(n1)] = u;
                rr[etch_f77_rt::f_idx(n)] = u;
                ri[etch_f77_rt::f_idx(n1)] = v;
                ri[etch_f77_rt::f_idx(n)] = -v;
                __label = 160;
            }
            160 => {
                if etch_f77_rt::arith_cmp(n2) <= 0 {
                    __label = 1280;
                } else {
                    __label = 180;
                }
                continue 'dispatch;
            }
            180 => {
                // TESTS OF CONVERGENCE
                n1n2 = n1n1-ia;
                rmod = rr[etch_f77_rt::f_idx(n1)]*rr[etch_f77_rt::f_idx(n1)]+ri[etch_f77_rt::f_idx(n1)]*ri[etch_f77_rt::f_idx(n1)];
                eps = e10*f64::sqrt(rmod);
                if etch_f77_rt::arith_cmp(f64::abs(a[etch_f77_rt::f_idx(n1n2)])-eps) <= 0 {
                    __label = 1280;
                } else {
                    __label = 240;
                }
                continue 'dispatch;
            }
            240 => {
                if etch_f77_rt::arith_cmp(f64::abs(a[etch_f77_rt::f_idx(nn1)])-e10*f64::abs(a[etch_f77_rt::f_idx(nn)])) <= 0 {
                    __label = 1300;
                } else {
                    __label = 250;
                }
                continue 'dispatch;
            }
            250 => {
                if etch_f77_rt::arith_cmp(f64::abs(pan1-a[etch_f77_rt::f_idx(n1n2)])-f64::abs(a[etch_f77_rt::f_idx(n1n2)])*e6) <= 0 {
                    __label = 1240;
                } else {
                    __label = 260;
                }
                continue 'dispatch;
            }
            260 => {
                if etch_f77_rt::arith_cmp(f64::abs(pan-a[etch_f77_rt::f_idx(nn1)])-f64::abs(a[etch_f77_rt::f_idx(nn1)])*e6) <= 0 {
                    __label = 1240;
                } else {
                    __label = 300;
                }
                continue 'dispatch;
            }
            300 => {
                if etch_f77_rt::arith_cmp(it-maxit) < 0 {
                    __label = 320;
                } else {
                    __label = 1240;
                }
                continue 'dispatch;
            }
            320 => {
                // COMPUTE THE SHIFT
                j = 1;
                i = 1;
                __do_end_64 = 2;
                __do_step_64 = 1;
                if (__do_step_64 > 0 && i <= __do_end_64) || (__do_step_64 < 0 && i >= __do_end_64) {
                    __label = 1000064;
                } else {
                    __label = 2000064;
                }
            }
            1000064 => {
                k = np-i;
                if etch_f77_rt::arith_cmp(f64::abs(rr[etch_f77_rt::f_idx(k)]-prr[etch_f77_rt::f_idx(i)])+f64::abs(ri[etch_f77_rt::f_idx(k)]-pri[etch_f77_rt::f_idx(i)])-delta*(f64::abs(rr[etch_f77_rt::f_idx(k)]) +f64::abs(ri[etch_f77_rt::f_idx(k)]))) < 0 {
                    __label = 340;
                } else {
                    __label = 360;
                }
                continue 'dispatch;
            }
            340 => {
                j = j+i;
                __label = 360;
            }
            360 => {
                i = i + __do_step_64;
                if (__do_step_64 > 0 && i <= __do_end_64) || (__do_step_64 < 0 && i >= __do_end_64) {
                    __label = 1000064;
                    continue 'dispatch;
                }
                __label = 2000064;
            }
            2000064 => {
                match j {
                    1 => { __label = 440; continue 'dispatch; }
                    2 => { __label = 460; continue 'dispatch; }
                    3 => { __label = 460; continue 'dispatch; }
                    4 => { __label = 480; continue 'dispatch; }
                    _ => {}
                }
                __label = 440;
            }
            440 => {
                r = 0.0_f64;
                s = 0.0_f64;
                __label = 500;
                continue 'dispatch;
            }
            460 => {
                j = n+2-j;
                r = rr[etch_f77_rt::f_idx(j)]*rr[etch_f77_rt::f_idx(j)];
                s = rr[etch_f77_rt::f_idx(j)]+rr[etch_f77_rt::f_idx(j)];
                __label = 500;
                continue 'dispatch;
            }
            480 => {
                r = rr[etch_f77_rt::f_idx(n)]*rr[etch_f77_rt::f_idx(n1)]-ri[etch_f77_rt::f_idx(n)]*ri[etch_f77_rt::f_idx(n1)];
                s = rr[etch_f77_rt::f_idx(n)]+rr[etch_f77_rt::f_idx(n1)];
                __label = 500;
            }
            500 => {
                // SAVE THE LAST TWO SUBDIAGONAL TERMS AND THE ROOTS OF THE
                // SUBMATRIX BEFORE ITERATION
                pan = a[etch_f77_rt::f_idx(nn1)];
                pan1 = a[etch_f77_rt::f_idx(n1n2)];
                i = 1;
                let __do_end_164 = 2;
                let __do_step_164 = 1;
                while (__do_step_164 > 0 && i <= __do_end_164) || (__do_step_164 < 0 && i >= __do_end_164) {
                    k = np-i;
                    prr[etch_f77_rt::f_idx(i)] = rr[etch_f77_rt::f_idx(k)];
                    pri[etch_f77_rt::f_idx(i)] = ri[etch_f77_rt::f_idx(k)];
                    i = i + __do_step_164;
                }
                // SEARCH FOR A PARTITION OF THE MATRIX, DEFINED BY P AND Q
                p = n2;
                ipi = n1n2;
                j = 2;
                __do_end_87 = n2;
                __do_step_87 = 1;
                if (__do_step_87 > 0 && j <= __do_end_87) || (__do_step_87 < 0 && j >= __do_end_87) {
                    __label = 1000087;
                } else {
                    __label = 2000087;
                }
            }
            1000087 => {
                ipi = ipi - ia - 1;
                if etch_f77_rt::arith_cmp(f64::abs(a[etch_f77_rt::f_idx(ipi)])-eps) <= 0 {
                    __label = 600;
                } else {
                    __label = 530;
                }
                continue 'dispatch;
            }
            530 => {
                ipip = ipi+ia;
                ipip2 = ipip+ia;
                d = a[etch_f77_rt::f_idx(ipip)]*(a[etch_f77_rt::f_idx(ipip)]-s)+a[etch_f77_rt::f_idx(ipip2)]*a[etch_f77_rt::f_idx(ipip+1)]+r;
                match etch_f77_rt::arith_cmp(d) {
                    -1 => { __label = 540; }
                    0 => { __label = 560; }
                    _ => { __label = 540; }
                }
                continue 'dispatch;
            }
            540 => {
                if etch_f77_rt::arith_cmp(f64::abs(a[etch_f77_rt::f_idx(ipi)]*a[etch_f77_rt::f_idx(ipip+1)])*(f64::abs(a[etch_f77_rt::f_idx(ipip)]+a[etch_f77_rt::f_idx(ipip2+1)]-s)+ f64::abs(a[etch_f77_rt::f_idx(ipip2+2)]))-f64::abs(d)*eps) <= 0 {
                    __label = 620;
                } else {
                    __label = 560;
                }
                continue 'dispatch;
            }
            560 => {
                p = n1-j;
                j = j + __do_step_87;
                if (__do_step_87 > 0 && j <= __do_end_87) || (__do_step_87 < 0 && j >= __do_end_87) {
                    __label = 1000087;
                    continue 'dispatch;
                }
                __label = 2000087;
            }
            2000087 => {
                __label = 600;
            }
            600 => {
                q = p;
                __label = 680;
                continue 'dispatch;
            }
            620 => {
                p1 = p-1;
                q = p;
                i = 1;
                __do_end_101 = p1;
                __do_step_101 = 1;
                if (__do_step_101 > 0 && i <= __do_end_101) || (__do_step_101 < 0 && i >= __do_end_101) {
                    __label = 1000101;
                } else {
                    __label = 2000101;
                }
            }
            1000101 => {
                ipi = ipi - ia - 1;
                if etch_f77_rt::arith_cmp(f64::abs(a[etch_f77_rt::f_idx(ipi)])-eps) <= 0 {
                    __label = 680;
                } else {
                    __label = 660;
                }
                continue 'dispatch;
            }
            660 => {
                q = q-1;
                i = i + __do_step_101;
                if (__do_step_101 > 0 && i <= __do_end_101) || (__do_step_101 < 0 && i >= __do_end_101) {
                    __label = 1000101;
                    continue 'dispatch;
                }
                __label = 2000101;
            }
            2000101 => {
                __label = 680;
            }
            680 => {
                // QR DOUBLE ITERATION
                ii = (p-1)*ia+p;
                i = p;
                __do_end_106 = n1;
                __do_step_106 = 1;
                if (__do_step_106 > 0 && i <= __do_end_106) || (__do_step_106 < 0 && i >= __do_end_106) {
                    __label = 1000106;
                } else {
                    __label = 2000106;
                }
            }
            1000106 => {
                ii1 = ii-ia;
                iip = ii+ia;
                match etch_f77_rt::arith_cmp(i-p) {
                    -1 => { __label = 720; }
                    0 => { __label = 700; }
                    _ => { __label = 720; }
                }
                continue 'dispatch;
            }
            700 => {
                ipi = ii+1;
                ipip = iip+1;
                // INITIALIZATION OF THE TRANSFORMATION
                g1 = a[etch_f77_rt::f_idx(ii)]*(a[etch_f77_rt::f_idx(ii)]-s)+a[etch_f77_rt::f_idx(iip)]*a[etch_f77_rt::f_idx(ipi)]+r;
                g2 = a[etch_f77_rt::f_idx(ipi)]*(a[etch_f77_rt::f_idx(ipip)]+a[etch_f77_rt::f_idx(ii)]-s);
                g3 = a[etch_f77_rt::f_idx(ipi)]*a[etch_f77_rt::f_idx(ipip+1)];
                a[etch_f77_rt::f_idx(ipi+1)] = 0.0_f64;
                __label = 780;
                continue 'dispatch;
            }
            720 => {
                g1 = a[etch_f77_rt::f_idx(ii1)];
                g2 = a[etch_f77_rt::f_idx(ii1+1)];
                if etch_f77_rt::arith_cmp(i-n2) <= 0 {
                    __label = 740;
                } else {
                    __label = 760;
                }
                continue 'dispatch;
            }
            740 => {
                g3 = a[etch_f77_rt::f_idx(ii1+2)];
                __label = 780;
                continue 'dispatch;
            }
            760 => {
                g3 = 0.0_f64;
                __label = 780;
            }
            780 => {
                cap = f64::sqrt(g1*g1+g2*g2+g3*g3);
                match etch_f77_rt::arith_cmp(cap) {
                    -1 => { __label = 800; }
                    0 => { __label = 860; }
                    _ => { __label = 800; }
                }
                continue 'dispatch;
            }
            800 => {
                if etch_f77_rt::arith_cmp(g1) < 0 {
                    __label = 820;
                } else {
                    __label = 840;
                }
                continue 'dispatch;
            }
            820 => {
                cap = -cap;
                __label = 840;
            }
            840 => {
                t = g1+cap;
                psi1 = g2/t;
                psi2 = g3/t;
                alpha = 2.0e0_f64/(1.0e0_f64+psi1*psi1+psi2*psi2);
                __label = 880;
                continue 'dispatch;
            }
            860 => {
                alpha = 2.0_f64;
                psi1 = 0.0_f64;
                psi2 = 0.0_f64;
                __label = 880;
            }
            880 => {
                match etch_f77_rt::arith_cmp(i-q) {
                    -1 => { __label = 900; }
                    0 => { __label = 960; }
                    _ => { __label = 900; }
                }
                continue 'dispatch;
            }
            900 => {
                match etch_f77_rt::arith_cmp(i-p) {
                    -1 => { __label = 920; }
                    0 => { __label = 940; }
                    _ => { __label = 920; }
                }
                continue 'dispatch;
            }
            920 => {
                a[etch_f77_rt::f_idx(ii1)] = -cap;
                __label = 960;
                continue 'dispatch;
            }
            940 => {
                a[etch_f77_rt::f_idx(ii1)] = -a[etch_f77_rt::f_idx(ii1)];
                __label = 960;
            }
            960 => {
                // ROW OPERATION
                ij = ii;
                j = i;
                __do_end_141 = n;
                __do_step_141 = 1;
                if (__do_step_141 > 0 && j <= __do_end_141) || (__do_step_141 < 0 && j >= __do_end_141) {
                    __label = 1000141;
                } else {
                    __label = 2000141;
                }
            }
            1000141 => {
                t = psi1*a[etch_f77_rt::f_idx(ij+1)];
                if etch_f77_rt::arith_cmp(i-n1) < 0 {
                    __label = 980;
                } else {
                    __label = 1000;
                }
                continue 'dispatch;
            }
            980 => {
                ip2j = ij+2;
                t = t+psi2*a[etch_f77_rt::f_idx(ip2j)];
                __label = 1000;
            }
            1000 => {
                eta = alpha*(t+a[etch_f77_rt::f_idx(ij)]);
                a[etch_f77_rt::f_idx(ij)] = a[etch_f77_rt::f_idx(ij)]-eta;
                a[etch_f77_rt::f_idx(ij+1)] = a[etch_f77_rt::f_idx(ij+1)]-psi1*eta;
                if etch_f77_rt::arith_cmp(i-n1) < 0 {
                    __label = 1020;
                } else {
                    __label = 1040;
                }
                continue 'dispatch;
            }
            1020 => {
                a[etch_f77_rt::f_idx(ip2j)] = a[etch_f77_rt::f_idx(ip2j)]-psi2*eta;
                __label = 1040;
            }
            1040 => {
                ij = ij+ia;
                j = j + __do_step_141;
                if (__do_step_141 > 0 && j <= __do_end_141) || (__do_step_141 < 0 && j >= __do_end_141) {
                    __label = 1000141;
                    continue 'dispatch;
                }
                __label = 2000141;
            }
            2000141 => {
                // COLUMN OPERATION
                if etch_f77_rt::arith_cmp(i-n1) < 0 {
                    __label = 1080;
                } else {
                    __label = 1060;
                }
                continue 'dispatch;
            }
            1060 => {
                k = n;
                __label = 1100;
                continue 'dispatch;
            }
            1080 => {
                k = i+2;
                __label = 1100;
            }
            1100 => {
                ip = iip-i;
                j = q;
                __do_end_157 = k;
                __do_step_157 = 1;
                if (__do_step_157 > 0 && j <= __do_end_157) || (__do_step_157 < 0 && j >= __do_end_157) {
                    __label = 1000157;
                } else {
                    __label = 2000157;
                }
            }
            1000157 => {
                jip = ip+j;
                ji = jip-ia;
                t = psi1*a[etch_f77_rt::f_idx(jip)];
                if etch_f77_rt::arith_cmp(i-n1) < 0 {
                    __label = 1120;
                } else {
                    __label = 1140;
                }
                continue 'dispatch;
            }
            1120 => {
                jip2 = jip+ia;
                t = t+psi2*a[etch_f77_rt::f_idx(jip2)];
                __label = 1140;
            }
            1140 => {
                eta = alpha*(t+a[etch_f77_rt::f_idx(ji)]);
                a[etch_f77_rt::f_idx(ji)] = a[etch_f77_rt::f_idx(ji)]-eta;
                a[etch_f77_rt::f_idx(jip)] = a[etch_f77_rt::f_idx(jip)]-eta*psi1;
                if etch_f77_rt::arith_cmp(i-n1) < 0 {
                    __label = 1160;
                } else {
                    __label = 1180;
                }
                continue 'dispatch;
            }
            1160 => {
                a[etch_f77_rt::f_idx(jip2)] = a[etch_f77_rt::f_idx(jip2)]-eta*psi2;
                __label = 1180;
            }
            1180 => {
                j = j + __do_step_157;
                if (__do_step_157 > 0 && j <= __do_end_157) || (__do_step_157 < 0 && j >= __do_end_157) {
                    __label = 1000157;
                    continue 'dispatch;
                }
                __label = 2000157;
            }
            2000157 => {
                if etch_f77_rt::arith_cmp(i-n2) < 0 {
                    __label = 1200;
                } else {
                    __label = 1220;
                }
                continue 'dispatch;
            }
            1200 => {
                ji = ii+3;
                jip = ji+ia;
                jip2 = jip+ia;
                eta = alpha*psi2*a[etch_f77_rt::f_idx(jip2)];
                a[etch_f77_rt::f_idx(ji)] = -eta;
                a[etch_f77_rt::f_idx(jip)] = -eta*psi1;
                a[etch_f77_rt::f_idx(jip2)] = a[etch_f77_rt::f_idx(jip2)]-eta*psi2;
                __label = 1220;
            }
            1220 => {
                ii = iip+1;
                i = i + __do_step_106;
                if (__do_step_106 > 0 && i <= __do_end_106) || (__do_step_106 < 0 && i >= __do_end_106) {
                    __label = 1000106;
                    continue 'dispatch;
                }
                __label = 2000106;
            }
            2000106 => {
                it = it+1;
                __label = 60;
                continue 'dispatch;
            }
            1240 => {
                // END OF ITERATION
                if etch_f77_rt::arith_cmp(f64::abs(a[etch_f77_rt::f_idx(nn1)])-f64::abs(a[etch_f77_rt::f_idx(n1n2)])) < 0 {
                    __label = 1300;
                } else {
                    __label = 1280;
                }
                continue 'dispatch;
            }
            1280 => {
                // TWO EIGENVALUES HAVE BEEN FOUND
                iana[etch_f77_rt::f_idx(n)] = 0;
                iana[etch_f77_rt::f_idx(n1)] = 2;
                n = n2;
                if etch_f77_rt::arith_cmp(n2) <= 0 {
                    __label = 1400;
                } else {
                    __label = 20;
                }
                continue 'dispatch;
            }
            1300 => {
                // ONE EIGENVALUE HAS BEEN FOUND
                rr[etch_f77_rt::f_idx(n)] = a[etch_f77_rt::f_idx(nn)];
                ri[etch_f77_rt::f_idx(n)] = 0.0_f64;
                iana[etch_f77_rt::f_idx(n)] = 1;
                if etch_f77_rt::arith_cmp(n1) <= 0 {
                    __label = 1400;
                } else {
                    __label = 1320;
                }
                continue 'dispatch;
            }
            1320 => {
                n = n1;
                __label = 20;
                continue 'dispatch;
            }
            1400 => {
                k = 0;
                i = 1;
                let __do_end_302 = m;
                let __do_step_302 = 1;
                while (__do_step_302 > 0 && i <= __do_end_302) || (__do_step_302 < 0 && i >= __do_end_302) {
                    rra[etch_f77_rt::f_idx(i)] = (rr[etch_f77_rt::f_idx(i)]) as f32;
                    rri[etch_f77_rt::f_idx(i)] = (ri[etch_f77_rt::f_idx(i)]) as f32;
                    j = 1;
                    let __do_end_305 = m;
                    let __do_step_305 = 1;
                    while (__do_step_305 > 0 && j <= __do_end_305) || (__do_step_305 < 0 && j >= __do_end_305) {
                        k = k+1;
                        b[etch_f77_rt::f_idx(k)] = (a[etch_f77_rt::f_idx(k)]) as f32;
                        j = j + __do_step_305;
                    }
                    i = i + __do_step_302;
                }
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
    fn ateig_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_m: i32 = 2i32;
            let mut a_a: Vec<f64> = vec![0.0f64; 2048];
            a_a[0] = -2.000000_f64;
            a_a[1] = -1.250000_f64;
            a_a[2] = 2.500000_f64;
            a_a[3] = -3.000000_f64;
            a_a[4] = 2.750000_f64;
            a_a[5] = -1.000000_f64;
            a_a[6] = 1.750000_f64;
            a_a[7] = 0.250000_f64;
            a_a[8] = 2.000000_f64;
            a_a[9] = 1.250000_f64;
            a_a[10] = -2.750000_f64;
            a_a[11] = 2.250000_f64;
            a_a[12] = -1.000000_f64;
            a_a[13] = 3.250000_f64;
            a_a[14] = 3.750000_f64;
            a_a[15] = 0.750000_f64;
            a_a[16] = 1.000000_f64;
            a_a[17] = 3.500000_f64;
            a_a[18] = 2.750000_f64;
            a_a[19] = -2.750000_f64;
            a_a[20] = 2.000000_f64;
            a_a[21] = 3.500000_f64;
            a_a[22] = -1.000000_f64;
            a_a[23] = 1.500000_f64;
            a_a[24] = 0.750000_f64;
            a_a[25] = 3.000000_f64;
            a_a[26] = -3.500000_f64;
            a_a[27] = 0.500000_f64;
            a_a[28] = -0.750000_f64;
            a_a[29] = 2.000000_f64;
            a_a[30] = -3.500000_f64;
            a_a[31] = 2.250000_f64;
            let mut a_rr: Vec<f64> = vec![0.0f64; 2048];
            a_rr[0] = -3.250000_f64;
            a_rr[1] = 3.500000_f64;
            a_rr[2] = 2.750000_f64;
            a_rr[3] = 3.000000_f64;
            a_rr[4] = 2.250000_f64;
            a_rr[5] = -2.500000_f64;
            a_rr[6] = -0.500000_f64;
            a_rr[7] = 2.250000_f64;
            a_rr[8] = 0.750000_f64;
            a_rr[9] = 3.250000_f64;
            a_rr[10] = 3.500000_f64;
            a_rr[11] = -1.750000_f64;
            a_rr[12] = 0.750000_f64;
            a_rr[13] = -2.000000_f64;
            a_rr[14] = -3.250000_f64;
            a_rr[15] = -3.750000_f64;
            a_rr[16] = -3.500000_f64;
            a_rr[17] = -2.750000_f64;
            a_rr[18] = -0.750000_f64;
            a_rr[19] = -3.500000_f64;
            a_rr[20] = 0.500000_f64;
            a_rr[21] = 3.750000_f64;
            a_rr[22] = -2.000000_f64;
            a_rr[23] = 1.750000_f64;
            a_rr[24] = -1.500000_f64;
            a_rr[25] = 1.750000_f64;
            a_rr[26] = 2.750000_f64;
            a_rr[27] = -0.250000_f64;
            a_rr[28] = -3.750000_f64;
            a_rr[29] = 2.000000_f64;
            a_rr[30] = 1.250000_f64;
            a_rr[31] = 2.000000_f64;
            let mut a_ri: Vec<f64> = vec![0.0f64; 2048];
            a_ri[0] = 3.750000_f64;
            a_ri[1] = 3.250000_f64;
            a_ri[2] = 2.000000_f64;
            a_ri[3] = 2.500000_f64;
            a_ri[4] = -1.000000_f64;
            a_ri[5] = -3.500000_f64;
            a_ri[6] = 3.250000_f64;
            a_ri[7] = 0.750000_f64;
            a_ri[8] = 2.250000_f64;
            a_ri[9] = -3.250000_f64;
            a_ri[10] = 2.500000_f64;
            a_ri[11] = 3.000000_f64;
            a_ri[12] = 3.500000_f64;
            a_ri[13] = 1.500000_f64;
            a_ri[14] = 1.500000_f64;
            a_ri[15] = -2.000000_f64;
            a_ri[16] = -1.500000_f64;
            a_ri[17] = 1.250000_f64;
            a_ri[18] = -2.250000_f64;
            a_ri[19] = 0.750000_f64;
            a_ri[20] = 0.750000_f64;
            a_ri[21] = 3.250000_f64;
            a_ri[22] = -2.000000_f64;
            a_ri[23] = -0.250000_f64;
            a_ri[24] = 2.750000_f64;
            a_ri[25] = 3.500000_f64;
            a_ri[26] = -1.000000_f64;
            a_ri[27] = -0.500000_f64;
            a_ri[28] = -2.750000_f64;
            a_ri[29] = 2.250000_f64;
            a_ri[30] = 3.500000_f64;
            a_ri[31] = -3.000000_f64;
            let mut a_iana: Vec<i32> = vec![0i32; 2048];
            a_iana[0] = 1i32;
            a_iana[1] = 2i32;
            a_iana[2] = 3i32;
            a_iana[3] = 4i32;
            a_iana[4] = 1i32;
            a_iana[5] = 2i32;
            a_iana[6] = 3i32;
            a_iana[7] = 4i32;
            a_iana[8] = 1i32;
            a_iana[9] = 2i32;
            a_iana[10] = 3i32;
            a_iana[11] = 4i32;
            a_iana[12] = 1i32;
            a_iana[13] = 2i32;
            a_iana[14] = 3i32;
            a_iana[15] = 4i32;
            a_iana[16] = 1i32;
            a_iana[17] = 2i32;
            a_iana[18] = 3i32;
            a_iana[19] = 4i32;
            a_iana[20] = 1i32;
            a_iana[21] = 2i32;
            a_iana[22] = 3i32;
            a_iana[23] = 4i32;
            a_iana[24] = 1i32;
            a_iana[25] = 2i32;
            a_iana[26] = 3i32;
            a_iana[27] = 4i32;
            a_iana[28] = 1i32;
            a_iana[29] = 2i32;
            a_iana[30] = 3i32;
            a_iana[31] = 4i32;
            let mut a_ia: i32 = 1i32;
            let mut a_b: Vec<f32> = vec![0.0f32; 2048];
            a_b[0] = -3.500000_f32;
            a_b[1] = -3.750000_f32;
            a_b[2] = 0.750000_f32;
            a_b[3] = 3.750000_f32;
            a_b[4] = 0.750000_f32;
            a_b[5] = 1.250000_f32;
            a_b[6] = 1.500000_f32;
            a_b[7] = -2.250000_f32;
            a_b[8] = -1.250000_f32;
            a_b[9] = 3.000000_f32;
            a_b[10] = -2.250000_f32;
            a_b[11] = -0.250000_f32;
            a_b[12] = -0.500000_f32;
            a_b[13] = -2.250000_f32;
            a_b[14] = 0.750000_f32;
            a_b[15] = -1.500000_f32;
            a_b[16] = -3.500000_f32;
            a_b[17] = -3.500000_f32;
            a_b[18] = -0.250000_f32;
            a_b[19] = 3.000000_f32;
            a_b[20] = -3.000000_f32;
            a_b[21] = -0.250000_f32;
            a_b[22] = -0.500000_f32;
            a_b[23] = 0.750000_f32;
            a_b[24] = 3.750000_f32;
            a_b[25] = -0.500000_f32;
            a_b[26] = 2.250000_f32;
            a_b[27] = -3.250000_f32;
            a_b[28] = 3.250000_f32;
            a_b[29] = 2.750000_f32;
            a_b[30] = 3.000000_f32;
            a_b[31] = 1.750000_f32;
            let mut a_rra: Vec<f32> = vec![0.0f32; 2048];
            a_rra[0] = 3.000000_f32;
            a_rra[1] = -1.750000_f32;
            a_rra[2] = -1.750000_f32;
            a_rra[3] = -3.500000_f32;
            a_rra[4] = -1.000000_f32;
            a_rra[5] = 0.250000_f32;
            a_rra[6] = 3.250000_f32;
            a_rra[7] = -1.500000_f32;
            a_rra[8] = 3.000000_f32;
            a_rra[9] = 3.750000_f32;
            a_rra[10] = -0.500000_f32;
            a_rra[11] = 1.750000_f32;
            a_rra[12] = 2.500000_f32;
            a_rra[13] = 1.750000_f32;
            a_rra[14] = 1.250000_f32;
            a_rra[15] = -1.000000_f32;
            a_rra[16] = 1.750000_f32;
            a_rra[17] = 0.750000_f32;
            a_rra[18] = -2.500000_f32;
            a_rra[19] = 1.000000_f32;
            a_rra[20] = 3.000000_f32;
            a_rra[21] = -2.250000_f32;
            a_rra[22] = 1.250000_f32;
            a_rra[23] = -1.250000_f32;
            a_rra[24] = -3.250000_f32;
            a_rra[25] = -2.000000_f32;
            a_rra[26] = 0.750000_f32;
            a_rra[27] = -2.250000_f32;
            a_rra[28] = 1.000000_f32;
            a_rra[29] = -1.500000_f32;
            a_rra[30] = 1.000000_f32;
            a_rra[31] = 1.000000_f32;
            let mut a_rri: Vec<f32> = vec![0.0f32; 2048];
            a_rri[0] = 1.750000_f32;
            a_rri[1] = -2.000000_f32;
            a_rri[2] = 1.000000_f32;
            a_rri[3] = 0.750000_f32;
            a_rri[4] = 0.500000_f32;
            a_rri[5] = 2.750000_f32;
            a_rri[6] = 0.500000_f32;
            a_rri[7] = 0.750000_f32;
            a_rri[8] = -1.000000_f32;
            a_rri[9] = -2.250000_f32;
            a_rri[10] = -3.250000_f32;
            a_rri[11] = -3.250000_f32;
            a_rri[12] = -2.750000_f32;
            a_rri[13] = -3.250000_f32;
            a_rri[14] = -3.500000_f32;
            a_rri[15] = -3.500000_f32;
            a_rri[16] = 0.750000_f32;
            a_rri[17] = 1.500000_f32;
            a_rri[18] = 0.750000_f32;
            a_rri[19] = 0.500000_f32;
            a_rri[20] = -1.500000_f32;
            a_rri[21] = 0.750000_f32;
            a_rri[22] = 1.250000_f32;
            a_rri[23] = 1.000000_f32;
            a_rri[24] = 2.750000_f32;
            a_rri[25] = 3.000000_f32;
            a_rri[26] = -0.500000_f32;
            a_rri[27] = 3.000000_f32;
            a_rri[28] = 1.750000_f32;
            a_rri[29] = -3.250000_f32;
            a_rri[30] = 2.250000_f32;
            a_rri[31] = -1.500000_f32;
            ateig(a_m, &mut a_a, &mut a_rr, &mut a_ri, &mut a_iana, a_ia, &mut a_b, &mut a_rra, &mut a_rri);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       A({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rr.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      RR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ri.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      RI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_iana.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    IANA({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rra.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     RRA({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rri.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     RRI({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_m: i32 = 1i32;
            let mut a_a: Vec<f64> = vec![0.0f64; 2048];
            a_a[0] = 1.500000_f64;
            a_a[1] = 3.500000_f64;
            a_a[2] = 1.000000_f64;
            a_a[3] = 1.500000_f64;
            a_a[4] = -2.000000_f64;
            a_a[5] = -1.000000_f64;
            a_a[6] = 2.250000_f64;
            a_a[7] = 1.500000_f64;
            a_a[8] = -0.250000_f64;
            a_a[9] = 1.250000_f64;
            a_a[10] = 1.500000_f64;
            a_a[11] = 3.750000_f64;
            a_a[12] = -2.750000_f64;
            a_a[13] = 2.500000_f64;
            a_a[14] = -2.750000_f64;
            a_a[15] = 1.500000_f64;
            a_a[16] = -2.500000_f64;
            a_a[17] = 0.750000_f64;
            a_a[18] = -0.500000_f64;
            a_a[19] = -3.500000_f64;
            a_a[20] = 0.750000_f64;
            a_a[21] = 2.500000_f64;
            a_a[22] = 2.000000_f64;
            a_a[23] = -3.500000_f64;
            a_a[24] = -1.250000_f64;
            a_a[25] = -1.000000_f64;
            a_a[26] = 1.250000_f64;
            a_a[27] = 3.250000_f64;
            a_a[28] = -1.250000_f64;
            a_a[29] = 2.750000_f64;
            a_a[30] = 1.500000_f64;
            a_a[31] = 0.500000_f64;
            let mut a_rr: Vec<f64> = vec![0.0f64; 2048];
            a_rr[0] = 2.000000_f64;
            a_rr[1] = -1.250000_f64;
            a_rr[2] = -3.500000_f64;
            a_rr[3] = 3.250000_f64;
            a_rr[4] = -2.000000_f64;
            a_rr[5] = 1.000000_f64;
            a_rr[6] = 0.500000_f64;
            a_rr[7] = 3.500000_f64;
            a_rr[8] = -3.250000_f64;
            a_rr[9] = 3.250000_f64;
            a_rr[10] = 0.500000_f64;
            a_rr[11] = 3.000000_f64;
            a_rr[12] = 0.750000_f64;
            a_rr[13] = 1.500000_f64;
            a_rr[14] = 1.500000_f64;
            a_rr[15] = -3.750000_f64;
            a_rr[16] = 2.500000_f64;
            a_rr[17] = 0.750000_f64;
            a_rr[18] = -2.000000_f64;
            a_rr[19] = -2.000000_f64;
            a_rr[20] = -2.000000_f64;
            a_rr[21] = 1.750000_f64;
            a_rr[22] = 2.500000_f64;
            a_rr[23] = -2.750000_f64;
            a_rr[24] = -2.250000_f64;
            a_rr[25] = -3.500000_f64;
            a_rr[26] = 1.250000_f64;
            a_rr[27] = 2.000000_f64;
            a_rr[28] = 2.750000_f64;
            a_rr[29] = 1.750000_f64;
            a_rr[30] = -3.750000_f64;
            a_rr[31] = 2.500000_f64;
            let mut a_ri: Vec<f64> = vec![0.0f64; 2048];
            a_ri[0] = -3.250000_f64;
            a_ri[1] = 0.750000_f64;
            a_ri[2] = -1.000000_f64;
            a_ri[3] = -3.750000_f64;
            a_ri[4] = 3.750000_f64;
            a_ri[5] = -1.750000_f64;
            a_ri[6] = -2.000000_f64;
            a_ri[7] = 3.750000_f64;
            a_ri[8] = 0.750000_f64;
            a_ri[9] = 3.500000_f64;
            a_ri[10] = -3.250000_f64;
            a_ri[11] = -0.250000_f64;
            a_ri[12] = 1.500000_f64;
            a_ri[13] = -1.500000_f64;
            a_ri[14] = 1.250000_f64;
            a_ri[15] = 3.000000_f64;
            a_ri[16] = -3.500000_f64;
            a_ri[17] = 3.250000_f64;
            a_ri[18] = 1.000000_f64;
            a_ri[19] = 2.000000_f64;
            a_ri[20] = -2.000000_f64;
            a_ri[21] = 2.250000_f64;
            a_ri[22] = -2.500000_f64;
            a_ri[23] = -2.750000_f64;
            a_ri[24] = 0.250000_f64;
            a_ri[25] = 2.250000_f64;
            a_ri[26] = -0.500000_f64;
            a_ri[27] = -2.000000_f64;
            a_ri[28] = 0.750000_f64;
            a_ri[29] = 3.000000_f64;
            a_ri[30] = -1.250000_f64;
            a_ri[31] = -0.750000_f64;
            let mut a_iana: Vec<i32> = vec![0i32; 2048];
            a_iana[0] = 4i32;
            a_iana[1] = 1i32;
            a_iana[2] = 2i32;
            a_iana[3] = 3i32;
            a_iana[4] = 4i32;
            a_iana[5] = 1i32;
            a_iana[6] = 2i32;
            a_iana[7] = 3i32;
            a_iana[8] = 4i32;
            a_iana[9] = 1i32;
            a_iana[10] = 2i32;
            a_iana[11] = 3i32;
            a_iana[12] = 4i32;
            a_iana[13] = 1i32;
            a_iana[14] = 2i32;
            a_iana[15] = 3i32;
            a_iana[16] = 4i32;
            a_iana[17] = 1i32;
            a_iana[18] = 2i32;
            a_iana[19] = 3i32;
            a_iana[20] = 4i32;
            a_iana[21] = 1i32;
            a_iana[22] = 2i32;
            a_iana[23] = 3i32;
            a_iana[24] = 4i32;
            a_iana[25] = 1i32;
            a_iana[26] = 2i32;
            a_iana[27] = 3i32;
            a_iana[28] = 4i32;
            a_iana[29] = 1i32;
            a_iana[30] = 2i32;
            a_iana[31] = 3i32;
            let mut a_ia: i32 = 1i32;
            let mut a_b: Vec<f32> = vec![0.0f32; 2048];
            a_b[0] = -1.000000_f32;
            a_b[1] = 3.250000_f32;
            a_b[2] = -0.750000_f32;
            a_b[3] = 0.750000_f32;
            a_b[4] = -3.500000_f32;
            a_b[5] = 3.750000_f32;
            a_b[6] = 1.250000_f32;
            a_b[7] = -2.250000_f32;
            a_b[8] = 1.000000_f32;
            a_b[9] = -1.250000_f32;
            a_b[10] = -1.500000_f32;
            a_b[11] = 0.500000_f32;
            a_b[12] = -1.750000_f32;
            a_b[13] = -2.750000_f32;
            a_b[14] = 3.500000_f32;
            a_b[15] = 3.000000_f32;
            a_b[16] = -1.250000_f32;
            a_b[17] = 0.750000_f32;
            a_b[18] = 3.750000_f32;
            a_b[19] = -0.500000_f32;
            a_b[20] = -3.000000_f32;
            a_b[21] = 3.750000_f32;
            a_b[22] = 1.000000_f32;
            a_b[23] = -3.500000_f32;
            a_b[24] = 1.500000_f32;
            a_b[25] = 0.750000_f32;
            a_b[26] = -0.750000_f32;
            a_b[27] = -3.250000_f32;
            a_b[28] = 0.500000_f32;
            a_b[29] = 3.750000_f32;
            a_b[30] = 2.000000_f32;
            a_b[31] = -2.500000_f32;
            let mut a_rra: Vec<f32> = vec![0.0f32; 2048];
            a_rra[0] = -1.250000_f32;
            a_rra[1] = -2.250000_f32;
            a_rra[2] = 1.750000_f32;
            a_rra[3] = -1.000000_f32;
            a_rra[4] = -3.250000_f32;
            a_rra[5] = -2.250000_f32;
            a_rra[6] = 1.750000_f32;
            a_rra[7] = -0.750000_f32;
            a_rra[8] = -1.750000_f32;
            a_rra[9] = -0.750000_f32;
            a_rra[10] = -2.000000_f32;
            a_rra[11] = 2.750000_f32;
            a_rra[12] = 1.000000_f32;
            a_rra[13] = -2.750000_f32;
            a_rra[14] = 0.500000_f32;
            a_rra[15] = 0.750000_f32;
            a_rra[16] = 0.750000_f32;
            a_rra[17] = -3.750000_f32;
            a_rra[18] = -1.250000_f32;
            a_rra[19] = 2.500000_f32;
            a_rra[20] = 0.750000_f32;
            a_rra[21] = 0.250000_f32;
            a_rra[22] = -0.250000_f32;
            a_rra[23] = -2.250000_f32;
            a_rra[24] = 3.500000_f32;
            a_rra[25] = -2.250000_f32;
            a_rra[26] = -3.250000_f32;
            a_rra[27] = 3.000000_f32;
            a_rra[28] = 0.750000_f32;
            a_rra[29] = -2.250000_f32;
            a_rra[30] = -1.250000_f32;
            a_rra[31] = 1.750000_f32;
            let mut a_rri: Vec<f32> = vec![0.0f32; 2048];
            a_rri[0] = -0.250000_f32;
            a_rri[1] = -3.500000_f32;
            a_rri[2] = 0.750000_f32;
            a_rri[3] = -2.500000_f32;
            a_rri[4] = -2.500000_f32;
            a_rri[5] = -2.750000_f32;
            a_rri[6] = 1.250000_f32;
            a_rri[7] = -3.250000_f32;
            a_rri[8] = -2.250000_f32;
            a_rri[9] = 3.250000_f32;
            a_rri[10] = -1.000000_f32;
            a_rri[11] = -2.250000_f32;
            a_rri[12] = 0.750000_f32;
            a_rri[13] = 1.250000_f32;
            a_rri[14] = 3.000000_f32;
            a_rri[15] = -3.750000_f32;
            a_rri[16] = 2.250000_f32;
            a_rri[17] = -2.750000_f32;
            a_rri[18] = 0.750000_f32;
            a_rri[19] = -0.500000_f32;
            a_rri[20] = 2.250000_f32;
            a_rri[21] = -0.250000_f32;
            a_rri[22] = 2.250000_f32;
            a_rri[23] = 0.750000_f32;
            a_rri[24] = -1.500000_f32;
            a_rri[25] = 2.000000_f32;
            a_rri[26] = 1.250000_f32;
            a_rri[27] = -0.750000_f32;
            a_rri[28] = -3.500000_f32;
            a_rri[29] = 0.750000_f32;
            a_rri[30] = 0.750000_f32;
            a_rri[31] = -2.000000_f32;
            ateig(a_m, &mut a_a, &mut a_rr, &mut a_ri, &mut a_iana, a_ia, &mut a_b, &mut a_rra, &mut a_rri);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       A({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rr.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      RR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ri.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      RI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_iana.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    IANA({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rra.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     RRA({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rri.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     RRI({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_m: i32 = 1i32;
            let mut a_a: Vec<f64> = vec![0.0f64; 2048];
            a_a[0] = -1.000000_f64;
            a_a[1] = -1.500000_f64;
            a_a[2] = 0.250000_f64;
            a_a[3] = 3.250000_f64;
            a_a[4] = 2.500000_f64;
            a_a[5] = -3.500000_f64;
            a_a[6] = 2.250000_f64;
            a_a[7] = 3.500000_f64;
            a_a[8] = -0.500000_f64;
            a_a[9] = 1.500000_f64;
            a_a[10] = -1.750000_f64;
            a_a[11] = 2.750000_f64;
            a_a[12] = -3.000000_f64;
            a_a[13] = 1.750000_f64;
            a_a[14] = 2.500000_f64;
            a_a[15] = 0.750000_f64;
            a_a[16] = 3.750000_f64;
            a_a[17] = 3.750000_f64;
            a_a[18] = 1.250000_f64;
            a_a[19] = 1.750000_f64;
            a_a[20] = -3.250000_f64;
            a_a[21] = 2.250000_f64;
            a_a[22] = -2.250000_f64;
            a_a[23] = 1.250000_f64;
            a_a[24] = 2.000000_f64;
            a_a[25] = -3.250000_f64;
            a_a[26] = 1.500000_f64;
            a_a[27] = 1.500000_f64;
            a_a[28] = 0.500000_f64;
            a_a[29] = 0.500000_f64;
            a_a[30] = -2.750000_f64;
            a_a[31] = -0.250000_f64;
            let mut a_rr: Vec<f64> = vec![0.0f64; 2048];
            a_rr[0] = -0.750000_f64;
            a_rr[1] = -0.750000_f64;
            a_rr[2] = 1.500000_f64;
            a_rr[3] = 1.000000_f64;
            a_rr[4] = 3.000000_f64;
            a_rr[5] = 0.500000_f64;
            a_rr[6] = 3.250000_f64;
            a_rr[7] = -2.750000_f64;
            a_rr[8] = -2.500000_f64;
            a_rr[9] = -2.250000_f64;
            a_rr[10] = 3.750000_f64;
            a_rr[11] = 2.000000_f64;
            a_rr[12] = -0.250000_f64;
            a_rr[13] = 0.500000_f64;
            a_rr[14] = 1.500000_f64;
            a_rr[15] = -2.500000_f64;
            a_rr[16] = 3.250000_f64;
            a_rr[17] = -3.250000_f64;
            a_rr[18] = -1.250000_f64;
            a_rr[19] = -1.000000_f64;
            a_rr[20] = -2.250000_f64;
            a_rr[21] = 0.250000_f64;
            a_rr[22] = 2.250000_f64;
            a_rr[23] = -2.750000_f64;
            a_rr[24] = 3.750000_f64;
            a_rr[25] = 0.500000_f64;
            a_rr[26] = 1.500000_f64;
            a_rr[27] = 0.750000_f64;
            a_rr[28] = -2.000000_f64;
            a_rr[29] = -0.750000_f64;
            a_rr[30] = 3.750000_f64;
            a_rr[31] = 0.750000_f64;
            let mut a_ri: Vec<f64> = vec![0.0f64; 2048];
            a_ri[0] = 2.000000_f64;
            a_ri[1] = -2.500000_f64;
            a_ri[2] = 0.250000_f64;
            a_ri[3] = 1.000000_f64;
            a_ri[4] = 1.500000_f64;
            a_ri[5] = -2.500000_f64;
            a_ri[6] = 1.250000_f64;
            a_ri[7] = 0.750000_f64;
            a_ri[8] = -2.750000_f64;
            a_ri[9] = 0.750000_f64;
            a_ri[10] = 3.250000_f64;
            a_ri[11] = 1.250000_f64;
            a_ri[12] = -2.500000_f64;
            a_ri[13] = -1.500000_f64;
            a_ri[14] = 0.500000_f64;
            a_ri[15] = 0.750000_f64;
            a_ri[16] = 1.250000_f64;
            a_ri[17] = -2.000000_f64;
            a_ri[18] = -3.500000_f64;
            a_ri[19] = 2.750000_f64;
            a_ri[20] = 3.250000_f64;
            a_ri[21] = -0.250000_f64;
            a_ri[22] = 0.750000_f64;
            a_ri[23] = -2.750000_f64;
            a_ri[24] = 0.750000_f64;
            a_ri[25] = 1.500000_f64;
            a_ri[26] = -1.000000_f64;
            a_ri[27] = 0.750000_f64;
            a_ri[28] = 0.250000_f64;
            a_ri[29] = -1.000000_f64;
            a_ri[30] = 0.500000_f64;
            a_ri[31] = -1.500000_f64;
            let mut a_iana: Vec<i32> = vec![0i32; 2048];
            a_iana[0] = 3i32;
            a_iana[1] = 4i32;
            a_iana[2] = 1i32;
            a_iana[3] = 2i32;
            a_iana[4] = 3i32;
            a_iana[5] = 4i32;
            a_iana[6] = 1i32;
            a_iana[7] = 2i32;
            a_iana[8] = 3i32;
            a_iana[9] = 4i32;
            a_iana[10] = 1i32;
            a_iana[11] = 2i32;
            a_iana[12] = 3i32;
            a_iana[13] = 4i32;
            a_iana[14] = 1i32;
            a_iana[15] = 2i32;
            a_iana[16] = 3i32;
            a_iana[17] = 4i32;
            a_iana[18] = 1i32;
            a_iana[19] = 2i32;
            a_iana[20] = 3i32;
            a_iana[21] = 4i32;
            a_iana[22] = 1i32;
            a_iana[23] = 2i32;
            a_iana[24] = 3i32;
            a_iana[25] = 4i32;
            a_iana[26] = 1i32;
            a_iana[27] = 2i32;
            a_iana[28] = 3i32;
            a_iana[29] = 4i32;
            a_iana[30] = 1i32;
            a_iana[31] = 2i32;
            let mut a_ia: i32 = 3i32;
            let mut a_b: Vec<f32> = vec![0.0f32; 2048];
            a_b[0] = 2.500000_f32;
            a_b[1] = 1.000000_f32;
            a_b[2] = -1.000000_f32;
            a_b[3] = 0.750000_f32;
            a_b[4] = 1.000000_f32;
            a_b[5] = 0.250000_f32;
            a_b[6] = -0.750000_f32;
            a_b[7] = -2.250000_f32;
            a_b[8] = 0.750000_f32;
            a_b[9] = 3.500000_f32;
            a_b[10] = -1.500000_f32;
            a_b[11] = 2.750000_f32;
            a_b[12] = 2.500000_f32;
            a_b[13] = 1.500000_f32;
            a_b[14] = -1.750000_f32;
            a_b[15] = -2.500000_f32;
            a_b[16] = 1.250000_f32;
            a_b[17] = -0.750000_f32;
            a_b[18] = 1.000000_f32;
            a_b[19] = -0.750000_f32;
            a_b[20] = -0.500000_f32;
            a_b[21] = 3.000000_f32;
            a_b[22] = 0.250000_f32;
            a_b[23] = -0.500000_f32;
            a_b[24] = -2.750000_f32;
            a_b[25] = 2.250000_f32;
            a_b[26] = -2.250000_f32;
            a_b[27] = 1.000000_f32;
            a_b[28] = 1.750000_f32;
            a_b[29] = -2.000000_f32;
            a_b[30] = -2.750000_f32;
            a_b[31] = -1.000000_f32;
            let mut a_rra: Vec<f32> = vec![0.0f32; 2048];
            a_rra[0] = 1.750000_f32;
            a_rra[1] = -0.750000_f32;
            a_rra[2] = -2.250000_f32;
            a_rra[3] = -2.500000_f32;
            a_rra[4] = -2.250000_f32;
            a_rra[5] = 3.750000_f32;
            a_rra[6] = 1.500000_f32;
            a_rra[7] = -0.250000_f32;
            a_rra[8] = 3.750000_f32;
            a_rra[9] = 3.500000_f32;
            a_rra[10] = -3.250000_f32;
            a_rra[11] = 2.000000_f32;
            a_rra[12] = -1.750000_f32;
            a_rra[13] = -3.250000_f32;
            a_rra[14] = 2.000000_f32;
            a_rra[15] = 2.000000_f32;
            a_rra[16] = -1.750000_f32;
            a_rra[17] = 1.000000_f32;
            a_rra[18] = -2.750000_f32;
            a_rra[19] = 3.000000_f32;
            a_rra[20] = 3.000000_f32;
            a_rra[21] = 3.000000_f32;
            a_rra[22] = 3.000000_f32;
            a_rra[23] = -2.750000_f32;
            a_rra[24] = -0.250000_f32;
            a_rra[25] = 0.250000_f32;
            a_rra[26] = 0.500000_f32;
            a_rra[27] = -0.750000_f32;
            a_rra[28] = 1.000000_f32;
            a_rra[29] = 2.500000_f32;
            a_rra[30] = 3.750000_f32;
            a_rra[31] = -3.000000_f32;
            let mut a_rri: Vec<f32> = vec![0.0f32; 2048];
            a_rri[0] = -3.500000_f32;
            a_rri[1] = -3.250000_f32;
            a_rri[2] = 1.500000_f32;
            a_rri[3] = 1.750000_f32;
            a_rri[4] = -3.750000_f32;
            a_rri[5] = -2.500000_f32;
            a_rri[6] = -1.000000_f32;
            a_rri[7] = -1.750000_f32;
            a_rri[8] = 2.500000_f32;
            a_rri[9] = 0.500000_f32;
            a_rri[10] = 3.250000_f32;
            a_rri[11] = -0.750000_f32;
            a_rri[12] = -2.000000_f32;
            a_rri[13] = 1.750000_f32;
            a_rri[14] = -3.750000_f32;
            a_rri[15] = -3.250000_f32;
            a_rri[16] = 1.250000_f32;
            a_rri[17] = -0.250000_f32;
            a_rri[18] = 2.750000_f32;
            a_rri[19] = -2.250000_f32;
            a_rri[20] = -3.750000_f32;
            a_rri[21] = -3.000000_f32;
            a_rri[22] = -2.250000_f32;
            a_rri[23] = 3.500000_f32;
            a_rri[24] = -3.750000_f32;
            a_rri[25] = -0.750000_f32;
            a_rri[26] = -3.250000_f32;
            a_rri[27] = -1.000000_f32;
            a_rri[28] = 3.500000_f32;
            a_rri[29] = -0.500000_f32;
            a_rri[30] = 2.500000_f32;
            a_rri[31] = -1.500000_f32;
            ateig(a_m, &mut a_a, &mut a_rr, &mut a_ri, &mut a_iana, a_ia, &mut a_b, &mut a_rra, &mut a_rri);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       A({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rr.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      RR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ri.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      RI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_iana.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    IANA({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rra.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     RRA({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_rri.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     RRI({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/ateig.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
