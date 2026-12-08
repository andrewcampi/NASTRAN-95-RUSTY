//! Port of `vendor/nastran95/mds/chkfil.f` (`PROGRAM CHKFIL`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `PROGRAM CHKFIL`.
pub fn run(ctx: &mut crate::commons::Context) {
    let mut card: etch_f77_rt::FStr = etch_f77_rt::FStr::new(80);
    let mut iexit: i32 = 0i32;
    let mut inptp: i32 = 0i32;
    let mut iplt2: i32 = 0i32;
    let mut iplt20: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                {
                    let __unit: i32 = 5;
                    let __line_opt: Option<String> = ctx.io.read_line(__unit);
                    if let Some(__line) = __line_opt {
                        let __fields = etch_f77_rt::split_formatted_fields("a80", &__line);
                        let mut __fi: usize = 0;
                        let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                        __fi += 1;
                        card.assign_str(__tok);
                    } else {
                    }
                }
                inptp = etch_f77_rt::f_index(&(card), &(etch_f77_rt::FStr::from_literal("NPTP")));
                iplt2 = etch_f77_rt::f_index(&(card), &(etch_f77_rt::FStr::from_literal("PLT")));
                iexit = 0;
                if inptp != 0 {
                    iexit = 1;
                }
                if iplt2 != 0 {
                    iexit = iexit + 10;
                }
                if iexit == 0 {
                    __label = 700;
                    continue 'dispatch;
                }
                if iexit == 1 {
                    {
                        let __u: i32 = 77;
                        let __iostat: i32 = ctx.io.open_unit(__u, Some("nogood1"), Some("unknown"));
                        let _ = __iostat;
                    }
                }
                if iexit == 10 {
                    {
                        let __u: i32 = 77;
                        let __iostat: i32 = ctx.io.open_unit(__u, Some("nogood2"), Some("unknown"));
                        let _ = __iostat;
                    }
                }
                if iexit == 11 {
                    {
                        let __u: i32 = 77;
                        let __iostat: i32 = ctx.io.open_unit(__u, Some("nogood3"), Some("unknown"));
                        let _ = __iostat;
                    }
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(etch_f77_rt::FStr::from_literal(" iexit=")));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(iexit));
                    let __unit: i32 = 77;
                    ctx.io.write_list(__unit, &__io_args);
                }
                {
                    let __u: i32 = 77;
                    let __iostat: i32 = ctx.io.close_unit(__u, false);
                    let _ = __iostat;
                }
                __label = 700;
            }
            700 => {
                etch_f77_rt::f_exit(iexit);
                break;
            }
            _ => break,
        }
    }
}
