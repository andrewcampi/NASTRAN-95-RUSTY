      PROGRAM KHRBDR
C     Auto-generated bit-exact parity driver for KHRBCD (Rusty Etch).
      CHARACTER*80 A_KHR80
      INTEGER A_BCD4(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_KHR80 = 'AB10XYZW1234MNOPAB10XYZW1234MNOPAB10XYZW1234MNOPAB10XYZW1234MNOPAB10XYZW1234MNOP'
      DO 101 IDX_K = 1, 2048
         A_BCD4(IDX_K) = 0
  101 CONTINUE
      A_BCD4(1) = 1
      A_BCD4(2) = 2
      A_BCD4(3) = 3
      A_BCD4(4) = 4
      A_BCD4(5) = 1
      A_BCD4(6) = 2
      A_BCD4(7) = 3
      A_BCD4(8) = 4
      A_BCD4(9) = 1
      A_BCD4(10) = 2
      A_BCD4(11) = 3
      A_BCD4(12) = 4
      A_BCD4(13) = 1
      A_BCD4(14) = 2
      A_BCD4(15) = 3
      A_BCD4(16) = 4
      A_BCD4(17) = 1
      A_BCD4(18) = 2
      A_BCD4(19) = 3
      A_BCD4(20) = 4
      A_BCD4(21) = 1
      A_BCD4(22) = 2
      A_BCD4(23) = 3
      A_BCD4(24) = 4
      A_BCD4(25) = 1
      A_BCD4(26) = 2
      A_BCD4(27) = 3
      A_BCD4(28) = 4
      A_BCD4(29) = 1
      A_BCD4(30) = 2
      A_BCD4(31) = 3
      A_BCD4(32) = 4
      CALL KHRBCD(A_KHR80, A_BCD4)
      WRITE (6, 900) 1
      WRITE (6, 905) 'KHR80', 1, A_KHR80
      DO 102 IDX_K = 1, 2048
         IF (A_BCD4(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BCD4', IDX_K, A_BCD4(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      A_KHR80 = 'AB20XYZW1234MNOPAB20XYZW1234MNOPAB20XYZW1234MNOPAB20XYZW1234MNOPAB20XYZW1234MNOP'
      DO 103 IDX_K = 1, 2048
         A_BCD4(IDX_K) = 0
  103 CONTINUE
      A_BCD4(1) = 4
      A_BCD4(2) = 1
      A_BCD4(3) = 2
      A_BCD4(4) = 3
      A_BCD4(5) = 4
      A_BCD4(6) = 1
      A_BCD4(7) = 2
      A_BCD4(8) = 3
      A_BCD4(9) = 4
      A_BCD4(10) = 1
      A_BCD4(11) = 2
      A_BCD4(12) = 3
      A_BCD4(13) = 4
      A_BCD4(14) = 1
      A_BCD4(15) = 2
      A_BCD4(16) = 3
      A_BCD4(17) = 4
      A_BCD4(18) = 1
      A_BCD4(19) = 2
      A_BCD4(20) = 3
      A_BCD4(21) = 4
      A_BCD4(22) = 1
      A_BCD4(23) = 2
      A_BCD4(24) = 3
      A_BCD4(25) = 4
      A_BCD4(26) = 1
      A_BCD4(27) = 2
      A_BCD4(28) = 3
      A_BCD4(29) = 4
      A_BCD4(30) = 1
      A_BCD4(31) = 2
      A_BCD4(32) = 3
      CALL KHRBCD(A_KHR80, A_BCD4)
      WRITE (6, 900) 2
      WRITE (6, 905) 'KHR80', 1, A_KHR80
      DO 104 IDX_K = 1, 2048
         IF (A_BCD4(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BCD4', IDX_K, A_BCD4(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      A_KHR80 = 'AB30XYZW1234MNOPAB30XYZW1234MNOPAB30XYZW1234MNOPAB30XYZW1234MNOPAB30XYZW1234MNOP'
      DO 105 IDX_K = 1, 2048
         A_BCD4(IDX_K) = 0
  105 CONTINUE
      A_BCD4(1) = 3
      A_BCD4(2) = 4
      A_BCD4(3) = 1
      A_BCD4(4) = 2
      A_BCD4(5) = 3
      A_BCD4(6) = 4
      A_BCD4(7) = 1
      A_BCD4(8) = 2
      A_BCD4(9) = 3
      A_BCD4(10) = 4
      A_BCD4(11) = 1
      A_BCD4(12) = 2
      A_BCD4(13) = 3
      A_BCD4(14) = 4
      A_BCD4(15) = 1
      A_BCD4(16) = 2
      A_BCD4(17) = 3
      A_BCD4(18) = 4
      A_BCD4(19) = 1
      A_BCD4(20) = 2
      A_BCD4(21) = 3
      A_BCD4(22) = 4
      A_BCD4(23) = 1
      A_BCD4(24) = 2
      A_BCD4(25) = 3
      A_BCD4(26) = 4
      A_BCD4(27) = 1
      A_BCD4(28) = 2
      A_BCD4(29) = 3
      A_BCD4(30) = 4
      A_BCD4(31) = 1
      A_BCD4(32) = 2
      CALL KHRBCD(A_KHR80, A_BCD4)
      WRITE (6, 900) 3
      WRITE (6, 905) 'KHR80', 1, A_KHR80
      DO 106 IDX_K = 1, 2048
         IF (A_BCD4(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BCD4', IDX_K, A_BCD4(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
