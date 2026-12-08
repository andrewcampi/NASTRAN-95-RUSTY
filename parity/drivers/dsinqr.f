      PROGRAM DSINDR
C     Auto-generated bit-exact parity driver for DSINQR (Rusty Etch).
      CHARACTER*16 A_DSN
      INTEGER A_ISTAT
      INTEGER A_ISIZE
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_DSN = 'AB10XYZW1234MNOP'
      A_ISTAT = 3
      A_ISIZE = 2
      CALL DSINQR(A_DSN, A_ISTAT, A_ISIZE)
      WRITE (6, 900) 1
      WRITE (6, 908) 'ISTAT', 1, A_ISTAT
      WRITE (6, 908) 'ISIZE', 1, A_ISIZE
C     ---- CASE 2 ----
      A_DSN = 'AB20XYZW1234MNOP'
      A_ISTAT = 0
      A_ISIZE = 0
      CALL DSINQR(A_DSN, A_ISTAT, A_ISIZE)
      WRITE (6, 900) 2
      WRITE (6, 908) 'ISTAT', 1, A_ISTAT
      WRITE (6, 908) 'ISIZE', 1, A_ISIZE
C     ---- CASE 3 ----
      A_DSN = 'AB30XYZW1234MNOP'
      A_ISTAT = -1
      A_ISIZE = -4
      CALL DSINQR(A_DSN, A_ISTAT, A_ISIZE)
      WRITE (6, 900) 3
      WRITE (6, 908) 'ISTAT', 1, A_ISTAT
      WRITE (6, 908) 'ISIZE', 1, A_ISIZE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
