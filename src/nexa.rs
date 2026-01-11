use std::rc::Rc;

pub fn arc(index: u8, turn_on: bool) -> String {
    fn code_tuple(mut code: u8) -> Rc<[u8]> {
        let mut s: Vec<u8> = Vec::new();
        for _ in 0..4 {
            if (code & 1) == 1 {
                s.extend_from_slice("$kk$".as_bytes());
            } else {
                s.extend_from_slice("$k$k".as_bytes());
            }
            code >>= 1;
        }
        s.into()
    }

    let mut out = Vec::new();

    let int_house = (index & 0xF0) >> 4;
    let index = index & 0xF;

    out.push(b'S');
    out.extend_from_slice(&code_tuple(int_house));
    out.extend_from_slice(&code_tuple(index));
    if turn_on {
        out.extend_from_slice(&code_tuple(0xe));
    } else {
        out.extend_from_slice(&code_tuple(0x6));
    }
    out.push(b'$');
    out.push(b'+');
    unsafe { String::from_utf8_unchecked(out) }
}

pub fn dump_tests() {
    for i in 0..=255 {
        let refval_on = arc(i, true);
        let refval_off = arc(i, false);

        println!("    assert_eq!(fun({i},true) ,{refval_on:?});");
        println!("    assert_eq!(fun({i},false) ,{refval_off:?});");
    }

    panic!();
}

#[test]
fn test_a1_on() {
    let refval = b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+";
    let a = arc(0x00, true);

    assert_eq!(refval.len(), a.len());
    assert_eq!(refval, a.as_bytes());

    let a = arc(0x00, false);

    let refval = b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+";
    assert_eq!(refval.len(), a.len());
    assert_eq!(refval, a.as_bytes());
}

#[test]
fn test_all() {
    let fun = arc;
    assert_eq!(
        fun(0, true),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(0, false),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(1, true),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(1, false),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(2, true),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(2, false),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(3, true),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(3, false),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(4, true),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(4, false),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(5, true),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(5, false),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(6, true),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(6, false),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(7, true),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(7, false),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(8, true),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(8, false),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(9, true),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(9, false),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(10, true),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(10, false),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(11, true),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(11, false),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(12, true),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(12, false),
        "S$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(13, true),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(13, false),
        "S$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(14, true),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(14, false),
        "S$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(15, true),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(15, false),
        "S$k$k$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(16, true),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(16, false),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(17, true),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(17, false),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(18, true),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(18, false),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(19, true),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(19, false),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(20, true),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(20, false),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(21, true),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(21, false),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(22, true),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(22, false),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(23, true),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(23, false),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(24, true),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(24, false),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(25, true),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(25, false),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(26, true),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(26, false),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(27, true),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(27, false),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(28, true),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(28, false),
        "S$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(29, true),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(29, false),
        "S$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(30, true),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(30, false),
        "S$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(31, true),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(31, false),
        "S$kk$$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(32, true),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(32, false),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(33, true),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(33, false),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(34, true),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(34, false),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(35, true),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(35, false),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(36, true),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(36, false),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(37, true),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(37, false),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(38, true),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(38, false),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(39, true),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(39, false),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(40, true),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(40, false),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(41, true),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(41, false),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(42, true),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(42, false),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(43, true),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(43, false),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(44, true),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(44, false),
        "S$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(45, true),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(45, false),
        "S$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(46, true),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(46, false),
        "S$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(47, true),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(47, false),
        "S$k$k$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(48, true),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(48, false),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(49, true),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(49, false),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(50, true),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(50, false),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(51, true),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(51, false),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(52, true),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(52, false),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(53, true),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(53, false),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(54, true),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(54, false),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(55, true),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(55, false),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(56, true),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(56, false),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(57, true),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(57, false),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(58, true),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(58, false),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(59, true),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(59, false),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(60, true),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(60, false),
        "S$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(61, true),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(61, false),
        "S$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(62, true),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(62, false),
        "S$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(63, true),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(63, false),
        "S$kk$$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(64, true),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(64, false),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(65, true),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(65, false),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(66, true),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(66, false),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(67, true),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(67, false),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(68, true),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(68, false),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(69, true),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(69, false),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(70, true),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(70, false),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(71, true),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(71, false),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(72, true),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(72, false),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(73, true),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(73, false),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(74, true),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(74, false),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(75, true),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(75, false),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(76, true),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(76, false),
        "S$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(77, true),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(77, false),
        "S$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(78, true),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(78, false),
        "S$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(79, true),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(79, false),
        "S$k$k$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(80, true),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(80, false),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(81, true),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(81, false),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(82, true),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(82, false),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(83, true),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(83, false),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(84, true),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(84, false),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(85, true),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(85, false),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(86, true),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(86, false),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(87, true),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(87, false),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(88, true),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(88, false),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(89, true),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(89, false),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(90, true),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(90, false),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(91, true),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(91, false),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(92, true),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(92, false),
        "S$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(93, true),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(93, false),
        "S$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(94, true),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(94, false),
        "S$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(95, true),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(95, false),
        "S$kk$$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(96, true),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(96, false),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(97, true),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(97, false),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(98, true),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(98, false),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(99, true),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(99, false),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(100, true),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(100, false),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(101, true),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(101, false),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(102, true),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(102, false),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(103, true),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(103, false),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(104, true),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(104, false),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(105, true),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(105, false),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(106, true),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(106, false),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(107, true),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(107, false),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(108, true),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(108, false),
        "S$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(109, true),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(109, false),
        "S$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(110, true),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(110, false),
        "S$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(111, true),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(111, false),
        "S$k$k$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(112, true),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(112, false),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(113, true),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(113, false),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(114, true),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(114, false),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(115, true),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(115, false),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(116, true),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(116, false),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(117, true),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(117, false),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(118, true),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(118, false),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(119, true),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(119, false),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(120, true),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(120, false),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(121, true),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(121, false),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(122, true),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(122, false),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(123, true),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(123, false),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(124, true),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(124, false),
        "S$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(125, true),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(125, false),
        "S$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(126, true),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(126, false),
        "S$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(127, true),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(127, false),
        "S$kk$$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(128, true),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(128, false),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(129, true),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(129, false),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(130, true),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(130, false),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(131, true),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(131, false),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(132, true),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(132, false),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(133, true),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(133, false),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(134, true),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(134, false),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(135, true),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(135, false),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(136, true),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(136, false),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(137, true),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(137, false),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(138, true),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(138, false),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(139, true),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(139, false),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(140, true),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(140, false),
        "S$k$k$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(141, true),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(141, false),
        "S$k$k$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(142, true),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(142, false),
        "S$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(143, true),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(143, false),
        "S$k$k$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(144, true),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(144, false),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(145, true),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(145, false),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(146, true),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(146, false),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(147, true),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(147, false),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(148, true),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(148, false),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(149, true),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(149, false),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(150, true),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(150, false),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(151, true),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(151, false),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(152, true),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(152, false),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(153, true),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(153, false),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(154, true),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(154, false),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(155, true),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(155, false),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(156, true),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(156, false),
        "S$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(157, true),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(157, false),
        "S$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(158, true),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(158, false),
        "S$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(159, true),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(159, false),
        "S$kk$$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(160, true),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(160, false),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(161, true),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(161, false),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(162, true),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(162, false),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(163, true),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(163, false),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(164, true),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(164, false),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(165, true),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(165, false),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(166, true),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(166, false),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(167, true),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(167, false),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(168, true),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(168, false),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(169, true),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(169, false),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(170, true),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(170, false),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(171, true),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(171, false),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(172, true),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(172, false),
        "S$k$k$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(173, true),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(173, false),
        "S$k$k$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(174, true),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(174, false),
        "S$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(175, true),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(175, false),
        "S$k$k$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(176, true),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(176, false),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(177, true),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(177, false),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(178, true),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(178, false),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(179, true),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(179, false),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(180, true),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(180, false),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(181, true),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(181, false),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(182, true),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(182, false),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(183, true),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(183, false),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(184, true),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(184, false),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(185, true),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(185, false),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(186, true),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(186, false),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(187, true),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(187, false),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(188, true),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(188, false),
        "S$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(189, true),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(189, false),
        "S$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(190, true),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(190, false),
        "S$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(191, true),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(191, false),
        "S$kk$$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(192, true),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(192, false),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(193, true),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(193, false),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(194, true),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(194, false),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(195, true),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(195, false),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(196, true),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(196, false),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(197, true),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(197, false),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(198, true),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(198, false),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(199, true),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(199, false),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(200, true),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(200, false),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(201, true),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(201, false),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(202, true),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(202, false),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(203, true),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(203, false),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(204, true),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(204, false),
        "S$k$k$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(205, true),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(205, false),
        "S$k$k$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(206, true),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(206, false),
        "S$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(207, true),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(207, false),
        "S$k$k$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(208, true),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(208, false),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(209, true),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(209, false),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(210, true),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(210, false),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(211, true),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(211, false),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(212, true),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(212, false),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(213, true),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(213, false),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(214, true),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(214, false),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(215, true),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(215, false),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(216, true),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(216, false),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(217, true),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(217, false),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(218, true),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(218, false),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(219, true),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(219, false),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(220, true),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(220, false),
        "S$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(221, true),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(221, false),
        "S$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(222, true),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(222, false),
        "S$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(223, true),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(223, false),
        "S$kk$$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(224, true),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(224, false),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(225, true),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(225, false),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(226, true),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(226, false),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(227, true),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(227, false),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(228, true),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(228, false),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(229, true),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(229, false),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(230, true),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(230, false),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(231, true),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(231, false),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(232, true),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(232, false),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(233, true),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(233, false),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(234, true),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(234, false),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(235, true),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(235, false),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(236, true),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(236, false),
        "S$k$k$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(237, true),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(237, false),
        "S$k$k$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(238, true),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(238, false),
        "S$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(239, true),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(239, false),
        "S$k$k$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(240, true),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(240, false),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(241, true),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(241, false),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(242, true),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(242, false),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(243, true),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(243, false),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(244, true),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(244, false),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(245, true),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(245, false),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(246, true),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(246, false),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(247, true),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(247, false),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(248, true),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(248, false),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(249, true),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(249, false),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(250, true),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(250, false),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(251, true),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(251, false),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(252, true),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(252, false),
        "S$kk$$kk$$kk$$kk$$k$k$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(253, true),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(253, false),
        "S$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(254, true),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(254, false),
        "S$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
    assert_eq!(
        fun(255, true),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$kk$$+"
    );
    assert_eq!(
        fun(255, false),
        "S$kk$$kk$$kk$$kk$$kk$$kk$$kk$$kk$$k$k$kk$$kk$$k$k$+"
    );
}
