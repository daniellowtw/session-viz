use std::process::Command;
use std::path::Path;

fn main() {
    let frontend_dir = Path::new("frontend");
    
    // Only build frontend if package.json exists
    if !frontend_dir.join("package.json").exists() {
        println!("cargo:warning=frontend/package.json not found, skipping frontend build");
        return;
    }

    // Tell cargo to re-run if frontend source changes
    println!("cargo:rerun-if-changed=frontend/src");
    println!("cargo:rerun-if-changed=frontend/index.html");
    println!("cargo:rerun-if-changed=frontend/package.json");
    println!("cargo:rerun-if-changed=frontend/vite.config.ts");
    println!("cargo:rerun-if-changed=frontend/tailwind.config.js");

    // Find npm
    let npm = if cfg!(target_os = "windows") { "npm.cmd" } else { "npm" };
    
    // Install deps if node_modules doesn't exist
    if !frontend_dir.join("node_modules").exists() {
        let status = Command::new(npm)
            .arg("install")
            .current_dir(frontend_dir)
            .status()
            .expect("failed to run npm install");
        
        if !status.success() {
            panic!("npm install failed");
        }
    }

    // Build frontend
    let status = Command::new(npm)
        .args(["run", "build"])
        .current_dir(frontend_dir)
        .status()
        .expect("failed to run npm run build");

    if !status.success() {
        panic!("frontend build failed");
    }

    println!("cargo:warning=Frontend built successfully");
}
