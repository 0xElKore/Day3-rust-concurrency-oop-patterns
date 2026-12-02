use std::cell::RefCell;
use std::rc::Rc;

fn append(rf: &Rc<RefCell<Vec<String>>>, msg: String) {
    rf.borrow_mut().push(msg);
}

fn main() {
    let owner1: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));

    let owner2: Rc<RefCell<Vec<String>>> = Rc::clone(&owner1);
    let owner3 = Rc::clone(&owner1);

    append(&owner1, String::from("hello"));
    append(&owner2, String::from("World"));

    owner1.borrow_mut().push(String::from("test"));
    owner1.borrow_mut().push(String::from("test2"));

    let logs = owner1.borrow();

    println!("{}", logs.join(" "));
}
