import "./App.css";
import { LiquidGlassSwitcher } from "./liquidGlass";

function App() {
	return (
		<>
			<header data-tauri-drag-region className="titlebar"></header>
			<div style={{ padding: 16 }}>
				<LiquidGlassSwitcher />
			</div>
		</>
	);
}

export default App;
