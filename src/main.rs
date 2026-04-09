mod vault;

use vault :: {Account, AccountStatus};

use std::collections::HashMap;

fn main (){
  //  * 1. We create a map where key(owner -> String) and value(Account-> Full Data).

    let mut vault : HashMap<String, Account> = HashMap::new();

//  * 2. Inserting data. We use the name as a key so we can find it later.

let name1 = String::from("Paul Lumumba");
vault.insert(name1.clone(), Account::new(name1, 76890.98));

let name2 = String::from("Nelson Mandela");
vault.insert(name2.clone(), Account::new(name2, 67890.89));


// * 3. Instant lookup, No more looping like in vectors, if we want paul we just ask for him.

let search_name = "Paul Lumumba";

if let Some(account) = vault.get_mut(search_name){
    account.deposit(7898.90);
}else{
    println!("{} account not found", search_name)
}

// * Global Update, if you want to update everyone you can still loop.
println!("--Running Monthly Deposits for all accounts--");
for (name, account) in &mut vault{
    println!(" processing {}", name);
    account.deposit(10.0);
}

}
