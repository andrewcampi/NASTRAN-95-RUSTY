      PROGRAM NUMTDR
C     Auto-generated bit-exact parity driver for NUMTYP (Rusty Etch).
      INTEGER A_IVALUE
      INTEGER NUMTYP, RES_VAL
      EXTERNAL NUMTYP
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_IVALUE = 4
      RES_VAL = NUMTYP(A_IVALUE)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 2 ----
      A_IVALUE = 0
      RES_VAL = NUMTYP(A_IVALUE)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 3 ----
      A_IVALUE = -2
      RES_VAL = NUMTYP(A_IVALUE)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
