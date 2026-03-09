fn main() {
    // 1. Mutabilidad: Agregamos 'mut'
    let mut saludo = String::from("Hola");
    saludo.push_str(", mundo!"); 
    println!("{}", saludo);

    // 2. Ownership: Clonamos para mantener la variable original
    let tarea1 = String::from("Aprender Rust");
    let mut lista_tareas = vec![tarea1.clone()];
    
    // Ahora tarea1 sigue siendo válida aquí
    println!("He añadido la tarea: {}", tarea1); 

    // 3. Borrowing: Limitamos el alcance de la referencia inmutable
    {
        let referencia_inmutable = &lista_tareas[0];
        println!("La primera tarea es: {}", referencia_inmutable);
    } // Aquí muere la referencia inmutable
    
    // Ahora podemos modificar la lista con seguridad
    lista_tareas.push(String::from("Aprender Cargo")); 
}