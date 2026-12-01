#[derive(Debug)]
enum List {
    Node(i32, Box<List>),
    End,
}
fn walk(list: &List) -> (i32, i32) {
    match list {
        List::Node(n, bxNode) => {
            let (len, sum) = walk(bxNode);
            (1 + len, *n + sum)
        }
        List::End => (0, 0),
    }
}

fn main() {
    let list1: List = List::Node(
        1,
        Box::new(List::Node(2, Box::new(List::Node(3, Box::new(List::End))))),
    );
    let (len, sum) = walk(&list1);

    println!("list : {:?}", list1);
    println!("length : {}", len);
    println!("sum : {}", sum)
}
