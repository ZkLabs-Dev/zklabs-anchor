import * as anchor from "@project-serum/anchor";
import { Program } from "@project-serum/anchor";
import { zkbound } from "../target/types/zkbound";

describe("zkbound", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Zkbound as Program<zkbound>;

  it("binds a user with correct commitment", async () => {
    const authority = provider.wallet.publicKey;
    const [pda, bump] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from("user-binding"), authority.toBuffer()],
      program.programId
    );

    const proofData = Buffer.from("test-proof");
    const keccak = require("keccak");
    const commitment = keccak("keccak256").update(proofData).digest();

    await program.rpc.bindUser(Array.from(commitment), Array.from(proofData), {
      accounts: {
        userBinding: pda,
        authority: authority,
        systemProgram: anchor.web3.SystemProgram.programId,
      },
      signers: []
    });

    const account = await program.account.userBinding.fetch(pda);
    // basic check
    if (!account.initialized) throw new Error("Not initialized");
  });
});
