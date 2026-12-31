import { Logo } from "@/components/Logo";
import { LeftBracket, RightBracket } from "@/components/Brackets";

/*
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
function old_App() {
  const [file, setFile] = useState<File | null>(null);
  const [decrypted, setDecrypted] = useState<string>("");

  async function decryptArray(array: Uint8Array) {
    const result = await invoke<string>("decr", { data: array });
    return result;
  }

  async function encryptStr(str: string) {
    const result = await invoke<Uint8Array>("encr", { data: str });
    return result;
  }

  async function saveFile(fileName: string, data: string) {
    const result = await invoke<boolean>("save", { data, fileName });
    return result;
  }

  async function decrypt() {
    if (!file) return;
    const arrayBuffer = await file.arrayBuffer();
    const uint8Array = new Uint8Array(arrayBuffer);
    const decryptedArray = await decryptArray(uint8Array);
    setDecrypted(decryptedArray);
    const json = JSON.parse(decryptedArray);
    json.playerData.profileID = 3;
    console.log(json);
    const str = JSON.stringify(json);
    console.log(str);
    const encryptedArray = await encryptStr(str);
    console.log(encryptedArray);

    // save file using fs
    const success = await saveFile("user3.dat", str);

    if (success) {
      console.log("File saved successfully");
    } else {
      console.log("Failed to save file");
    }

  }

  return (
    <main className="container">
      <h1>Upload a file to decrypt it</h1>
      <input type="file" onChange={(e) => {
        if (e.target.files) setFile(e.target.files[0])
        else console.log("No files yet")
      }} />
      <button onClick={() => decrypt()}>Decrypt</button>
      <p>{decrypted}</p>
    </main>
  );
}
*/
function MainMenu() {
    const menuItems = [
        "VIEW SAVES",
        "OPTIONS",
        "ABOUT",
        "QUIT APP"
    ];

    return (
        <main className="flex flex-col items-center justify-center h-screen w-screen relative z-10 overflow-hidden menu-bg-effect bg-radial to-black/100">
            <div className="mb-[7vh] w-full max-w-[80vw] flex justify-center filter drop-shadow-[0_0_20px_rgba(255,255,255,0.4)] animate-logo-glow flex-shrink min-h-0">
                <div className="h-[45vh] w-full flex items-center justify-center">
                    <Logo />
                </div>
            </div>

            <nav className="w-full max-w-lg flex-shrink-0">
                <ul className="list-none p-0 m-0 flex flex-col items-center gap-[2.5vh]">
                    {menuItems.map((item) => (
                        <li key={item} className="group flex items-center justify-center w-full relative">
                            <div className="relative flex items-center justify-center">
                                <LeftBracket className="absolute right-full translate-x-5 opacity-0 group-hover:opacity-100 group-hover:translate-x-0 transition-all duration-500 ease-out filter drop-shadow-[0_0_8px_rgba(255,255,255,0.6)] pointer-events-none w-[3.5vh] h-auto" />

                                <button className="bg-transparent border-none text-white text-[2.7vh] tracking-[0.02em] font-bold cursor-pointer transition-all duration-500 ease-out uppercase py-[0.5vh] px-[2vw] hover:text-white hover:drop-shadow-[0_0_20px_rgba(255,255,255,0.9)] hover:scale-110 whitespace-nowrap">
                                    {item}
                                </button>

                                <RightBracket className="absolute left-full -translate-x-5 opacity-0 group-hover:opacity-100 group-hover:translate-x-0 transition-all duration-500 ease-out filter drop-shadow-[0_0_8px_rgba(255,255,255,0.6)] pointer-events-none w-[3.5vh] h-auto" />
                            </div>
                        </li>
                    ))}
                </ul>
            </nav>
        </main>
    );
}

export default MainMenu;
