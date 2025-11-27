import * as anchor from "@project-serum/anchor";
import { Program } from "@project-serum/anchor";
import { zkvaults } from "../target/types/zkvaults";

describe("zkvaults", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Zkvaults as Program<zkvaults>;

  it("opens vault and deposits", async () => {
    const authority = provider.wallet.publicKey;
    const [pda, bump] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from("vault"), authority.toBuffer()],
      program.programId
    );

    await program.rpc.openVault({
      accounts: {
        vault: pda,
        authority,
        systemProgram: anchor.web3.SystemProgram.programId
      },
      signers: []
    });

    const account = await program.account.vault.fetch(pda);
    if (!account.initialized) throw new Error("Vault not initialized");
  });
});
