% Replays the reference rows tests/data/*.tsv (the data of the other languages, read in place) with the
% default settings. When RMR_BITS_FILE names the bits of the Rust calls, the bits must be equal.
setup_paths;
bits = containers.Map();
bf = getenv('RMR_BITS_FILE');
if ~isempty(bf)
  for r = tsv_lines_(bf)
    f = r{1};
    if numel(f) >= 3, bits(f{1}) = f(2:3); end
  end
end
rows = 0;
for file = {'bolometric', 'virial', 'xray_radio'}
  lines = strsplit(fileread(fullfile(repo_root, 'tests', 'data', [file{1} '.tsv'])), "\n");
  for n = 2:numel(lines)
    f = strsplit(lines{n}, "\t", 'CollapseDelimiters', false);
    if numel(f) < 4 || ~strcmp(f{2}, '-'), continue; end
    if ~exist(fullfile(matlab_dir, '+ricemath', '+agn', [f{1} '.m']), 'file'), continue; end
    key = sprintf('%s:%d', file{1}, n);
    if ~isempty(bf) && ~isKey(bits, key), continue; end
    args = num2cell(str2double(strsplit(f{3}, ';')));
    got = ricemath.agn.(f{1})(args{:});
    if isKey(bits, key)
      b = bits(key);
      check_(strcmp(f{1}, b{1}), ['function name differs for ' key]);
      check_(strcmp(num2hex(got), b{2}), ['bits differ for ' key]);
    else
      want = str2double(f{4});
      check_(abs(got - want) <= 1e-12 * max(1, abs(want)), sprintf('%s row %d: got %.17g, want %.17g', f{1}, n, got, want));
    end
    rows = rows + 1;
  end
end
check_(rows >= 5, 'fewer than 5 reference rows were replayed');
printf('ok test_replay (%d rows)\n', rows);
