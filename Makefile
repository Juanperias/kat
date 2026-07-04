QEMU=qemu-system-riscv64


.PHONY: run
run: build
	$(QEMU) -machine virt -bios default -nographic -d cpu_reset,unimp,guest_errors,int -D qemu.log  -serial mon:stdio --no-reboot -kernel dist/kat.elf

.PHONY: build
build: mkdist
	RUSTFLAGS="-C link-arg=-Tlinker.ld -C linker=rust-lld" cargo build --target  riscv64gc-unknown-none-elf

	cp target/riscv64gc-unknown-none-elf/debug/kat dist/kat.elf


.PHONY: mkdist
mkdist:
	mkdir -p dist
