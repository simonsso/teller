use std::rc::Rc;

pub fn arc(index: u8, turn_on: bool) -> Box<[u8]> {
    fn code_tuple(mut code: u8) -> Box<[u8]> {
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
    out.into()
}

pub fn dump_tests() {
    for i in 0..=255 {
        let refval_on = arc(i, true);
        let refval_off = arc(i, false);

        println!("    assert_eq!(fun({i},true),b{refval_on:?});");
        println!("    assert_eq!(fun({i},false),b{refval_off:?});");
    }

    panic!();
}

#[test]
fn test_a1_on() {
    // let refval = b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+";
    // let a = &arc(0x00, true);

    // assert_eq!(refval.len(), a.len());
    // assert_eq!(refval, a);

    // let a = & arc(0x00, false);

    // let refval = b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$k$k$+";
    // assert_eq!(refval.len(), a.len());
    // assert_eq!(refval, a);
}

#[test]
fn test_all() {
    let fun = arc;
    assert_eq!(fun(0,true), (*b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+").into());
}
