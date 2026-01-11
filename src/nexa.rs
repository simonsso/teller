pub fn arc(index:u8,turn_on:bool) -> String{

 fn code_tuple(mut code: u8) -> String {
    let mut s = String::new();
    for _ in 0..4 {
        if (code & 1) == 1 {
            s.push_str("$kk$");
        } else {
            s.push_str("$k$k");
        }
        code >>= 1;
    }
    s
}

let mut out = String::new();


let int_house= (index & 0xF0) >> 4;
let index = index & 0xF;

out.push('S');
out.push_str(&code_tuple(int_house));
out.push_str(&code_tuple(index));
//                       $k$k $kk$ $k k$$k $k$k
// out.push_str("$k$k$k$k$k$k");
if turn_on {
    out.push_str("$k$k$kk$$kk$$kk$$+");
}else{
    out.push_str("$k$kk$$kk$$k$k$k$+");
}
println!("{out} {}", out.len());
out
}


#[test]
fn test_a1_on(){

    let refval=  b"S$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$k$kk$$kk$$kk$$+";
    let a = arc(0x00,true);
    
    assert_eq!(refval.len(),a.len());
    assert_eq!(refval,a.as_bytes());

    let a = arc(0x00,false);
    
    assert_eq!(refval.len(),a.len());
    assert_eq!(refval,a.as_bytes());


}