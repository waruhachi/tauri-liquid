import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type VariantEntry = [string, number];

export function LiquidGlassSwitcher() {
	const [variants, setVariants] = useState<VariantEntry[]>([]);
	const [index, setIndex] = useState<number>(0);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState<string | null>(null);

	// NEW: hide/show UI
	const [hidden, setHidden] = useState(false);

	const sorted = useMemo(() => {
		return [...variants].sort((a, b) => a[1] - b[1]);
	}, [variants]);

	const current = sorted[index] ?? null;

	useEffect(() => {
		let cancelled = false;

		(async () => {
			try {
				setError(null);
				const v = (await invoke(
					"liquid_glass_known_variants",
				)) as VariantEntry[];
				if (cancelled) return;

				const sortedV = [...v].sort((a, b) => a[1] - b[1]);
				setVariants(sortedV);

				// Start at README-recommended "dock" (2) if it exists, else 0.
				const dockIndex = sortedV.findIndex(
					([, value]) => value === 11,
				);
				setIndex(dockIndex >= 0 ? dockIndex : 0);
			} catch (e) {
				if (!cancelled) setError(String(e));
			}
		})();

		return () => {
			cancelled = true;
		};
	}, []);

	async function applyVariant(nextIndex: number) {
		if (!sorted.length) return;

		const clamped =
			((nextIndex % sorted.length) + sorted.length) % sorted.length; // wrap
		const [, value] = sorted[clamped];

		try {
			setBusy(true);
			setError(null);
			await invoke("liquid_glass_set_variant", { variant: value });
			setIndex(clamped);
		} catch (e) {
			setError(String(e));
		} finally {
			setBusy(false);
		}
	}

	function prev() {
		void applyVariant(index - 1);
	}

	function next() {
		void applyVariant(index + 1);
	}

	// Optional: keyboard arrows (+ add "h" to hide/show)
	useEffect(() => {
		function onKeyDown(e: KeyboardEvent) {
			if (e.key === "ArrowLeft") {
				e.preventDefault();
				prev();
			} else if (e.key === "ArrowRight") {
				e.preventDefault();
				next();
			} else if (e.key.toLowerCase() === "h") {
				// NEW: quick toggle
				e.preventDefault();
				setHidden((v) => !v);
			}
		}
		window.addEventListener("keydown", onKeyDown);
		return () => window.removeEventListener("keydown", onKeyDown);
		// eslint-disable-next-line react-hooks/exhaustive-deps
	}, [index, sorted.length]);

	// NEW: floating toggle button (always visible)
	const ToggleButton = (
		<button
			onClick={() => setHidden((v) => !v)}
			aria-label={hidden ? "Show UI" : "Hide UI"}
			style={{
				position: "fixed",
				right: 14,
				bottom: 14,
				zIndex: 999999,
				padding: "10px 12px",
				borderRadius: 12,
				border: "1px solid rgba(255,255,255,0.2)",
				background: "rgba(0,0,0,0.35)",
				backdropFilter: "blur(10px)",
				WebkitBackdropFilter: "blur(10px)",
				color: "white",
				fontSize: 13,
				cursor: "pointer",
				userSelect: "none",
			}}
		>
			{hidden ? "Show" : "Hide"}
		</button>
	);

	if (!sorted.length) {
		return (
			<>
				{/* keep toggle available even while loading */}
				{ToggleButton}

				{!hidden ? (
					<div
						style={{
							color: "white",
							padding: 16,
							fontFamily: "system-ui, -apple-system, sans-serif",
						}}
					>
						Loading variants…
						{error ? (
							<div style={{ marginTop: 8, color: "crimson" }}>
								{error}
							</div>
						) : null}
					</div>
				) : null}
			</>
		);
	}

	const [name, value] = current!;

	return (
		<>
			{ToggleButton}

			{/* This whole UI disappears when hidden=true */}
			<div
				style={{
					position: "fixed",
					inset: 0,
					display: hidden ? "none" : "grid",
					placeItems: "center",
					fontFamily: "system-ui, -apple-system, sans-serif",
					color: "white",
					userSelect: "none",
				}}
			>
				<div
					style={{
						display: "grid",
						gridTemplateColumns: "auto 1fr auto",
						alignItems: "center",
						gap: 16,
						padding: "14px 18px",
						borderRadius: 14,
						background: "rgba(0,0,0,0.25)",
						backdropFilter: "blur(10px)",
						WebkitBackdropFilter: "blur(10px)",
						border: "1px solid rgba(255,255,255,0.15)",
						minWidth: 420,
					}}
				>
					<button
						onClick={prev}
						disabled={busy}
						aria-label="Previous style"
						style={{
							width: 44,
							height: 44,
							borderRadius: 12,
							border: "1px solid rgba(255,255,255,0.2)",
							background: "rgba(255,255,255,0.12)",
							color: "white",
							fontSize: 20,
							cursor: busy ? "not-allowed" : "pointer",
						}}
					>
						←
					</button>

					<div style={{ textAlign: "center" }}>
						<div style={{ fontSize: 14, opacity: 0.85 }}>
							Current style
						</div>
						<div
							style={{
								fontSize: 22,
								fontWeight: 700,
								marginTop: 4,
							}}
						>
							{name}
						</div>
						<div
							style={{
								fontSize: 12,
								opacity: 0.85,
								marginTop: 4,
							}}
						>
							variant {value} • {index + 1}/{sorted.length}
							{busy ? " • applying…" : ""}
						</div>
						{error ? (
							<div
								style={{
									marginTop: 8,
									color: "salmon",
									fontSize: 12,
								}}
							>
								{error}
							</div>
						) : null}
					</div>

					<button
						onClick={next}
						disabled={busy}
						aria-label="Next style"
						style={{
							width: 44,
							height: 44,
							borderRadius: 12,
							border: "1px solid rgba(255,255,255,0.2)",
							background: "rgba(255,255,255,0.12)",
							color: "white",
							fontSize: 20,
							cursor: busy ? "not-allowed" : "pointer",
						}}
					>
						→
					</button>
				</div>
			</div>
		</>
	);
}
