import { Logo } from "@/components/Logo";

function Undefined() {
  console.log("Undefined page, path: " + window.location.pathname);
  return (
    <main className="flex flex-col items-center justify-center h-screen w-screen relative z-10 overflow-hidden menu-bg-effect bg-radial to-black/100">
      <div className="mb-[7vh] w-full max-w-[80vw] flex justify-center filter drop-shadow-[0_0_20px_rgba(255,255,255,0.4)] animate-logo-glow flex-shrink min-h-0">
        <div className="h-[45vh] w-full flex items-center justify-center">
          <Logo />
        </div>
      </div>

      <h1 className="text-white text-[5vh] tracking-[0.01em] font-bold cursor-pointer transition-all duration-500 ease-out uppercase py-[0.5vh] px-[2vw] hover:text-white hover:drop-shadow-[0_0_20px_rgba(255,255,255,0.9)] whitespace-nowrap"></h1>
      <p>To witness sealed secrets, one must endure the harshest punishment.</p>
    </main>
  );
}

export default Undefined;
