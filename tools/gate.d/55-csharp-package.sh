# NuGet package of the C# binding: pack with the C library of this platform, check it, replay from the package.
step "C#: NuGet package RiceMath.Agn (pack, metadata, replay from the package only)"
cargo build --offline --locked -j 2 --release -p ricemath-agn-capi
nice -n 10 bash csharp/pack.sh
