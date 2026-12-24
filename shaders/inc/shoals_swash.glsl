float swash(vec2 p){float n=vnoise(p*.045)*6.28+vnoise(p*.012)*11.,k=.5+.5*sin(uTime*.62+n);return -.10+.42*k*k*(.55+.7*vnoise(p*.13+4.));}
