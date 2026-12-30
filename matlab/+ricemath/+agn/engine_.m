function varargout = engine_(meta, nout, set_key, args, opts)
% ENGINE_  The call engine of the generated functions. It holds no formula: it checks and expands the arguments
%   and passes them to the MEX gateway.
  settings_obj = [];
  corr = [];
  i = 1;
  while i <= numel(opts)
    o = opts{i};
    if isstruct(o) && isfield(o, 'ricemath_agn_settings')
      settings_obj = o; i = i + 1;
    elseif ischar(o) && i < numel(opts) && any(strcmp(o, {'settings', 'correlation'}))
      if strcmp(o, 'settings'), settings_obj = opts{i + 1}; else, corr = opts{i + 1}; end
      i = i + 2;
    else
      ricemath.agn.fail_('BadArgument', 'options', 'use the pairs ''settings'', s and ''correlation'', matrix');
    end
  end
  k = numel(args);
  vals = cell(1, k); sds = cell(1, k);
  uncertain = nout >= 2 || ~isempty(corr);
  for j = 1:k
    a = args{j}; name = meta.args{j};
    if meta.kinds(j) == 'd'
      if isstruct(a) && isfield(a, 'ricemath_agn_measured')
        vals{j} = a.value; sds{j} = a.std_dev; uncertain = true;
      else
        vals{j} = a; sds{j} = 0;
      end
      if ~(isnumeric(vals{j}) || islogical(vals{j})) || ~(isnumeric(sds{j}) || islogical(sds{j}))
        ricemath.agn.fail_('BadArgument', name, 'not a number');
      end
      vals{j} = double(vals{j}); sds{j} = double(sds{j});
    else
      vals{j} = enum_(a, name, meta.kinds(j)); sds{j} = 0;
    end
  end
  % Sizes: a scalar is repeated; all other arguments have the same size.
  shape = [1 1]; n = 1; have = false;
  for j = 1:k
    for c = {vals{j}, sds{j}}
      v = c{1};
      if numel(v) ~= 1
        if have && ~isequal(size(v), shape)
          ricemath.agn.fail_('Length', meta.args{j}, 'the arguments have different sizes');
        end
        shape = size(v); n = numel(v); have = true;
      end
    end
  end
  A = zeros(n, k); S = zeros(n, k);
  for j = 1:k
    A(:, j) = vals{j}(:) .* ones(n, 1);
    S(:, j) = sds{j}(:) .* ones(n, 1);
  end
  if meta.set_key
    if ~ischar(set_key) || isempty(set_key), ricemath.agn.fail_('BadArgument', 'set_key', 'one text value'); end
  else
    set_key = [];
  end
  if uncertain && ~isempty(corr), mode = 2; elseif uncertain, mode = 1; else, mode = 0; end
  if uncertain && ~meta.u
    ricemath.agn.fail_('Unavailable', 'std_dev', 'this function has no uncertain form');
  end
  if mode == 2
    nd = sum(meta.kinds == 'd');
    if ~isnumeric(corr) || ~isequal(size(corr), [nd nd])
      ricemath.agn.fail_('BadCorrelation', 'correlation', sprintf('use a %d by %d matrix', nd, nd));
    end
    corr = corr';  % the C library reads the matrix row by row
  end
  blk = [];
  if meta.settings, blk = ricemath.agn.block_(settings_obj); end
  r = ricemath_agn_mex('call', meta.name, blk, set_key, A, S, mode, corr);
  if r.status ~= 0
    if isempty(r.argument) && meta.set_key && r.status == 31, r.argument = 'set_key'; end
    ricemath.agn.raise_(r);
  end
  if meta.out == 'd'
    varargout{1} = reshape(r.value, shape);
  else
    cls = ricemath.agn.enums_('Class');
    names = cell(n, 1);
    for q = 1:n
      names{q} = cls.names{cls.codes == r.value(q)};
    end
    varargout{1} = text_(names, shape);
  end
  if uncertain
    varargout{2} = reshape(r.std_dev, shape);
    wn = {'none', 'near_limit', 'outside_calibration'};
    varargout{3} = text_(wn(r.warning + 1)', shape);
    varargout{4} = text_(r.warning_input, shape);
    if mode == 2, varargout{5} = r.gradient; end
  end
  varargout = varargout(1:max(nout, 1));
end

function t = text_(c, shape)
  c = c(:);
  if numel(c) == 1, t = c{1}; else, t = reshape(c, shape); end
end

function code = enum_(x, name, kind)
  names = {'L', 'Line'; 'W', 'WidthKind'; 'B', 'Band'; 'D', 'Doublet'};
  t = ricemath.agn.enums_(names{strcmp(names(:, 1), kind), 2});
  if ischar(x)
    hit = find(strcmpi(x, t.names), 1);
    if isempty(hit)
      ricemath.agn.fail_('OutOfRange', name, ['unknown name; use one of ' strjoin(t.names, ', ')]);
    end
    code = t.codes(hit);
  elseif isnumeric(x) && isscalar(x) && any(x == t.codes)
    code = double(x);
  else
    ricemath.agn.fail_('OutOfRange', name, ['use a name or one of the codes ' num2str(t.codes)]);
  end
end
