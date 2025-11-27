import * as anchor from "@project-serum/anchor";
import { Program } from "@project-serum/anchor";
import { zknft } from "../target/types/zknft";

describe("zknft", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Zknft as Program<zknft>;

  it("commits and reveals trait via commitment", async () => {
    const authority = provider.wallet.publicKey;
    const [pda, bump] = await anchor.web3.PublicKey.findProgramAddress(
      [Buffer.from("trait"), authority.toBuffer()],
      program.programId
    );

    const proofData = Buffer.from("trait-data");
    const keccak = require("keccak");
    const commitment = keccak("keccak256").update(proofData).digest();

    await program.rpc.commitTraits(Array.from(commitment), {
      accounts: {
        traitCommit: pda,
        authority,
        systemProgram: anchor.web3.SystemProgram.programId
      }
    });

    // reveal
    await program.rpc.revealTrait(Array.from(proofData), {
      accounts: {
        traitCommit: pda,
        authority
      }
    });

    const account = await program.account.traitCommit.fetch(pda);
    if (!account.revealed) throw new Error("Not revealed");
  });
});
