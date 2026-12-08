      PROGRAM INTLDR
C     Auto-generated bit-exact parity driver for INTLST (Rusty Etch).
      INTEGER A_LIST(2048)
      INTEGER A_N
      INTEGER A_SIGN
      INTEGER A_N1
      INTEGER A_N2
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         A_LIST(IDX_K) = 0
  101 CONTINUE
      A_LIST(1) = 1
      A_LIST(2) = 2
      A_LIST(3) = 3
      A_LIST(4) = 4
      A_LIST(5) = 1
      A_LIST(6) = 2
      A_LIST(7) = 3
      A_LIST(8) = 4
      A_LIST(9) = 1
      A_LIST(10) = 2
      A_LIST(11) = 3
      A_LIST(12) = 4
      A_LIST(13) = 1
      A_LIST(14) = 2
      A_LIST(15) = 3
      A_LIST(16) = 4
      A_LIST(17) = 1
      A_LIST(18) = 2
      A_LIST(19) = 3
      A_LIST(20) = 4
      A_LIST(21) = 1
      A_LIST(22) = 2
      A_LIST(23) = 3
      A_LIST(24) = 4
      A_LIST(25) = 1
      A_LIST(26) = 2
      A_LIST(27) = 3
      A_LIST(28) = 4
      A_LIST(29) = 1
      A_LIST(30) = 2
      A_LIST(31) = 3
      A_LIST(32) = 4
      A_N = 4
      A_SIGN = 1
      A_N1 = 3
      A_N2 = 1
      CALL INTLST(A_LIST, A_N, A_SIGN, A_N1, A_N2)
      WRITE (6, 900) 1
      WRITE (6, 908) 'N', 1, A_N
      WRITE (6, 908) 'SIGN', 1, A_SIGN
      WRITE (6, 908) 'N1', 1, A_N1
      WRITE (6, 908) 'N2', 1, A_N2
C     ---- CASE 2 ----
      DO 102 IDX_K = 1, 2048
         A_LIST(IDX_K) = 0
  102 CONTINUE
      A_LIST(1) = 4
      A_LIST(2) = 1
      A_LIST(3) = 2
      A_LIST(4) = 3
      A_LIST(5) = 4
      A_LIST(6) = 1
      A_LIST(7) = 2
      A_LIST(8) = 3
      A_LIST(9) = 4
      A_LIST(10) = 1
      A_LIST(11) = 2
      A_LIST(12) = 3
      A_LIST(13) = 4
      A_LIST(14) = 1
      A_LIST(15) = 2
      A_LIST(16) = 3
      A_LIST(17) = 4
      A_LIST(18) = 1
      A_LIST(19) = 2
      A_LIST(20) = 3
      A_LIST(21) = 4
      A_LIST(22) = 1
      A_LIST(23) = 2
      A_LIST(24) = 3
      A_LIST(25) = 4
      A_LIST(26) = 1
      A_LIST(27) = 2
      A_LIST(28) = 3
      A_LIST(29) = 4
      A_LIST(30) = 1
      A_LIST(31) = 2
      A_LIST(32) = 3
      A_N = 3
      A_SIGN = 1
      A_N1 = 1
      A_N2 = 1
      CALL INTLST(A_LIST, A_N, A_SIGN, A_N1, A_N2)
      WRITE (6, 900) 2
      WRITE (6, 908) 'N', 1, A_N
      WRITE (6, 908) 'SIGN', 1, A_SIGN
      WRITE (6, 908) 'N1', 1, A_N1
      WRITE (6, 908) 'N2', 1, A_N2
C     ---- CASE 3 ----
      DO 103 IDX_K = 1, 2048
         A_LIST(IDX_K) = 0
  103 CONTINUE
      A_LIST(1) = 3
      A_LIST(2) = 4
      A_LIST(3) = 1
      A_LIST(4) = 2
      A_LIST(5) = 3
      A_LIST(6) = 4
      A_LIST(7) = 1
      A_LIST(8) = 2
      A_LIST(9) = 3
      A_LIST(10) = 4
      A_LIST(11) = 1
      A_LIST(12) = 2
      A_LIST(13) = 3
      A_LIST(14) = 4
      A_LIST(15) = 1
      A_LIST(16) = 2
      A_LIST(17) = 3
      A_LIST(18) = 4
      A_LIST(19) = 1
      A_LIST(20) = 2
      A_LIST(21) = 3
      A_LIST(22) = 4
      A_LIST(23) = 1
      A_LIST(24) = 2
      A_LIST(25) = 3
      A_LIST(26) = 4
      A_LIST(27) = 1
      A_LIST(28) = 2
      A_LIST(29) = 3
      A_LIST(30) = 4
      A_LIST(31) = 1
      A_LIST(32) = 2
      A_N = 6
      A_SIGN = 1
      A_N1 = 2
      A_N2 = 1
      CALL INTLST(A_LIST, A_N, A_SIGN, A_N1, A_N2)
      WRITE (6, 900) 3
      WRITE (6, 908) 'N', 1, A_N
      WRITE (6, 908) 'SIGN', 1, A_SIGN
      WRITE (6, 908) 'N1', 1, A_N1
      WRITE (6, 908) 'N2', 1, A_N2
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
