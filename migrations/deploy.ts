import * as anchor from "@project-serum/anchor";
import { execSync } from "child_process";

async function main() {
  console.log("Building...");
  execSync("anchor build", { stdio: "inherit" });

  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  console.log("Deploying programs (use anchor deploy or CLI)...");

  // You can also call anchor CLI to deploy, or use web3 to upload.
  console.log("Run: anchor deploy --provider.cluster devnet");
}

main().catch(err => {
  console.error(err);
  process.exit(1);
});
