//! Mini-VMM hôte – prototype

use std::process;

fn main() {
    println!("pureOS-embedded VMM – démarrage de l’instance unikernel");

    // Dans le prototype on se contente de lancer QEMU
    // En production : KVM ioctls + injection d’image

    let status = process::Command::new("qemu-system-x86_64")
        .args([
            "-enable-kvm",
            "-cpu", "host",
            "-m", "512",
            "-nographic",
            "-serial", "stdio",
            "-kernel", "target/x86_64-unknown-none/release/kernel",
        ])
        .status()
        .expect("échec du lancement de QEMU");

    if !status.success() {
        eprintln!("QEMU s’est terminé avec un code d’erreur");
        process::exit(1);
    }
}
