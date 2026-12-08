      PROGRAM ALGPDR
C     Auto-generated bit-exact parity driver for ALGPB (Rusty Etch).
      INTEGER A_IDAT
      INTEGER A_NTYPE
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_IDAT = 3
      A_NTYPE = 1
      CALL ALGPB(A_IDAT, A_NTYPE)
      WRITE (6, 900) 1
      WRITE (6, 908) 'NTYPE', 1, A_NTYPE
C     ---- CASE 2 ----
      A_IDAT = 0
      A_NTYPE = 0
      CALL ALGPB(A_IDAT, A_NTYPE)
      WRITE (6, 900) 2
      WRITE (6, 908) 'NTYPE', 1, A_NTYPE
C     ---- CASE 3 ----
      A_IDAT = -3
      A_NTYPE = -1
      CALL ALGPB(A_IDAT, A_NTYPE)
      WRITE (6, 900) 3
      WRITE (6, 908) 'NTYPE', 1, A_NTYPE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
