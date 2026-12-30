function check_(cond, msg)
% CHECK_  Stops the test with the message when cond is false.
  if ~cond, error('test:failed', '%s', msg); end
end
