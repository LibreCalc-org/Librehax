APP = Librehax
TARGET = thumbv7em-none-eabihf
NWA = docs/assets/librehax-n0120.nwa
NWA_MAX_BYTES = 2500000

.PHONY: build
build:
	mkdir -p docs/assets
	cargo build --release
	npx --yes -- nwlink@1.0.0 nwa-bin --flash-length 4M target/$(TARGET)/release/$(APP) target/unstripped.bin
	arm-none-eabi-objcopy --strip-unneeded --keep-symbol=main target/$(TARGET)/release/$(APP) $(NWA)
	python3 -c 'import os,sys; p=sys.argv[1]; size=os.path.getsize(p); limit=int(sys.argv[2]); print(f"{size:,}/{limit:,} bytes"); sys.exit(0 if size <= limit else f"{p} exceeds the {limit}-byte package cap")' $(NWA) $(NWA_MAX_BYTES)
	npx --yes -- nwlink@1.0.0 nwa-name $(NWA)
	npx --yes -- nwlink@1.0.0 nwa-bin --flash-length 4M $(NWA) target/stripped.bin
	cmp target/unstripped.bin target/stripped.bin
